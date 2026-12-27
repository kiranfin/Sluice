//! The server's own questions while logging in, and the word that it did not wait.

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div,
};
use secrecy::SecretString;
use sluice_core::Login;
use sluice_remote::Question;

use super::prompt::Cancelled;
use crate::{
    components::{
        ActionButton, ButtonKind, Dialog, FieldEvent, FieldState, TextField, field_state, quoted,
        way_note,
    },
    model::{Phase, Session, Setback},
    strings, theme,
};

/// Width of the dialog with the questions.
const WIDTH: f32 = 460.;
/// Names of the fields; a server asks for no more than this at once.
const FIELDS: [&str; 8] = [
    "answer-0", "answer-1", "answer-2", "answer-3", "answer-4", "answer-5", "answer-6", "answer-7",
];

pub(crate) struct LoginQuestion {
    session: Entity<Session>,
    fields: Vec<Entity<FieldState>>,
    /// Keeps Escape working when no field has the keyboard.
    focus: FocusHandle,
    /// The connection and the question the fields were made for.
    asked: Option<(u64, u64)>,
    /// The dialog takes the keyboard when it is drawn next, which only happens in the tab on
    /// screen.
    wants_keyboard: bool,
    enters: Vec<Subscription>,
}

impl EventEmitter<Cancelled> for LoginQuestion {}

/// What each field is called, and whether what is typed into it is hidden.
fn labels(question: &Question) -> Vec<(String, bool)> {
    match question {
        Question::Password => vec![(strings::PASSWORD.into(), true)],
        Question::Server { prompts, .. } => prompts
            .iter()
            .map(|prompt| {
                let label = if prompt.label.is_empty() {
                    strings::ANSWER.get()
                } else {
                    &prompt.label
                };
                (label.to_owned(), prompt.hidden)
            })
            .collect(),
    }
}

impl LoginQuestion {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&session, window, |this, _, window, cx| {
            this.follow(window, cx);
        })
        .detach();
        Self {
            session,
            fields: Vec::new(),
            focus: cx.focus_handle(),
            asked: None,
            wants_keyboard: false,
            enters: Vec::new(),
        }
    }

    /// Makes empty fields for every new question.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let (question, open) = match session.phase() {
            Phase::Asks(question) => (Some(question.clone()), true),
            Phase::Setback(Setback::HungUp { noticed }) => (None, !noticed),
            _ => (None, false),
        };
        let now = open.then(|| (session.attempt(), session.round()));
        // The same numbers stand for the question and for the server giving up on it.
        let changed = now != self.asked || (question.is_none() && !self.fields.is_empty());
        if changed {
            self.asked = now;
            self.wants_keyboard = open;
            self.make_fields(question.as_ref(), window, cx);
        }
        cx.notify();
    }

    fn make_fields(
        &mut self,
        question: Option<&Question>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let wanted = question.map_or_else(Vec::new, labels);
        self.fields = wanted
            .iter()
            .take(FIELDS.len())
            .map(|(_, hidden)| field_state("", *hidden, window, cx))
            .collect();
        self.enters = self
            .fields
            .iter()
            .map(|field| {
                cx.subscribe_in(field, window, |this, _, event, window, cx| {
                    if matches!(event, FieldEvent::PressEnter { .. }) {
                        this.submit(window, cx);
                    }
                })
            })
            .collect();
    }

    /// The tab has come to the front.
    pub(crate) fn bring_forward(&mut self, cx: &mut Context<Self>) {
        self.wants_keyboard = self.asked.is_some();
        cx.notify();
    }

    /// Sends the answers once every field has one; until then Enter moves to the next.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let empty = |field: &&Entity<FieldState>| field.read(cx).value().is_empty();
        if let Some(missing) = self.fields.iter().find(empty) {
            missing.focus_handle(cx).focus(window, cx);
            return;
        }
        let answers = self
            .fields
            .iter()
            .map(|field| SecretString::from(field.read(cx).value().to_string()))
            .collect();
        for field in &self.fields {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.session
            .update(cx, |session, cx| session.answer(answers, cx));
    }

    fn questions(&self, question: &Question, cx: &mut Context<Self>) -> Dialog {
        let session = self.session.read(cx);
        let server = session.asking();
        let note = session.way_note();
        let title = strings::login_title(server.map_or("", |server| &server.name));
        let by_key = server.is_some_and(|server| {
            matches!(server.login, Login::KeyFile { .. } | Login::Agent { .. })
        });
        let lead = if by_key {
            strings::MORE_THAN_KEY
        } else {
            strings::MORE_THAN_PASSWORD
        };
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let mut dialog = Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(Cancelled));
        })
        .width(WIDTH);
        if let Some(note) = note {
            dialog = dialog.child(way_note(note, cx));
        }
        dialog = dialog.child(div().child(lead));
        if let Question::Server { message, .. } = question
            && !message.is_empty()
        {
            dialog = dialog.child(quoted(strings::SERVER_SAYS, message.clone(), cx));
        }
        for ((label, _), (id, field)) in labels(question)
            .into_iter()
            .zip(FIELDS.into_iter().zip(&self.fields))
        {
            dialog = dialog.child(TextField::new(id, label, field));
        }
        let note = div().text_color(muted).child(strings::ANSWERS_NOT_SAVED);
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Cancelled)));
        let confirm = ActionButton::new("dialog-confirm", strings::LOG_IN, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        dialog.child(note).buttons([confirm, cancel])
    }

    fn hung_up(&self) -> Dialog {
        let session = self.session.clone();
        let close = move |_: &mut Window, cx: &mut gpui_kit::App| {
            session.update(cx, Session::notice_hang_up);
        };
        let session = self.session.clone();
        let again = ActionButton::new("dialog-confirm", strings::TRY_AGAIN, ButtonKind::Primary)
            .on_click(move |_, _, cx| session.update(cx, Session::retry));
        let leave = close.clone();
        let leave = ActionButton::new("dialog-cancel", strings::CLOSE, ButtonKind::Secondary)
            .on_click(move |_, window, cx| leave(window, cx));
        Dialog::new(strings::LOGIN_ABORTED, &self.focus, close)
            .child(div().child(strings::HUNG_UP_BODY))
            .buttons([again, leave])
    }

    fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let phase = self.session.read(cx).phase().clone();
        let dialog = match phase {
            Phase::Asks(question) => self.questions(&question, cx),
            Phase::Setback(Setback::HungUp { noticed: false }) => self.hung_up(),
            _ => return None,
        };
        Some(dialog.into_any_element())
    }
}

impl Render for LoginQuestion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(dialog) = self.dialog(cx) else {
            return div();
        };
        if std::mem::take(&mut self.wants_keyboard) {
            let first = self.fields.first();
            let focus = first.map_or_else(|| self.focus.clone(), |field| field.focus_handle(cx));
            // After this frame, so that the dialog is there to take the keyboard.
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        div().absolute().inset_0().child(dialog)
    }
}

//! The question for a password or passphrase.

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div,
};
use secrecy::SecretString;

use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Dialog, FieldEvent, FieldState, TextField, field_state,
        way_note,
    },
    model::{Phase, SecretKind, SecretRequest, Session},
    strings, theme,
};

/// The user does not want to give the secret.
pub(crate) struct Cancelled;

pub(crate) struct Prompt {
    session: Entity<Session>,
    field: Entity<FieldState>,
    remember: bool,
    /// Keeps Escape working when the field does not have the keyboard.
    focus: FocusHandle,
    /// The question the field was prepared for.
    asked: Option<(u64, SecretRequest)>,
    /// The field takes the keyboard when the dialog is drawn next, which only happens in
    /// the tab on screen. A question in another tab must not catch what is typed here.
    wants_keyboard: bool,
    _enter: Subscription,
}

impl EventEmitter<Cancelled> for Prompt {}

impl Prompt {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = field_state("", true, window, cx);
        let enter = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            if matches!(event, FieldEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        cx.observe_in(&session, window, |this, _, window, cx| {
            this.follow(window, cx);
        })
        .detach();
        Self {
            session,
            field,
            remember: true,
            focus: cx.focus_handle(),
            asked: None,
            wants_keyboard: false,
            _enter: enter,
        }
    }

    fn request(&self, cx: &gpui_kit::App) -> Option<(u64, SecretRequest)> {
        let session = self.session.read(cx);
        match session.phase() {
            Phase::NeedsSecret(request) => Some((session.attempt(), *request)),
            _ => None,
        }
    }

    /// Empties and focuses the field for every new question.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let request = self.request(cx);
        if request != self.asked {
            self.asked = request;
            self.field
                .update(cx, |field, cx| field.set_value("", window, cx));
            self.wants_keyboard = request.is_some();
        }
        cx.notify();
    }

    /// The tab has come to the front.
    pub(crate) fn bring_forward(&mut self, cx: &mut Context<Self>) {
        self.wants_keyboard = self.asked.is_some();
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).value().to_string();
        if typed.is_empty() {
            return;
        }
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        // A second identical question, such as another wrong password, starts fresh.
        self.asked = None;
        let remember = self.remember;
        self.session.update(cx, |session, cx| {
            session.submit_secret(SecretString::from(typed), remember, cx);
        });
    }

    fn body(&self, request: SecretRequest, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (label, wrong) = match request.kind {
            SecretKind::Password => (strings::PASSWORD, strings::PASSWORD_WRONG),
            SecretKind::Passphrase => (strings::PASSPHRASE, strings::PASSPHRASE_WRONG),
        };
        let mut body = Vec::new();
        if request.rejected {
            let bad = theme::current(cx).colors.bad;
            body.push(div().text_color(bad).child(wrong).into_any_element());
        }
        body.push(TextField::new("secret", label, &self.field).into_any_element());
        if request.can_remember {
            let row = CheckRow::new(
                "remember",
                strings::REMEMBER,
                self.remember,
                cx.listener(|this, _, _, cx| {
                    this.remember = !this.remember;
                    cx.notify();
                }),
            );
            body.push(row.into_any_element());
        }
        body
    }
}

impl Render for Prompt {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((_, request)) = self.request(cx) else {
            return div();
        };
        if std::mem::take(&mut self.wants_keyboard) {
            let field = self.field.focus_handle(cx);
            // After this frame, so that the field is there to take the keyboard.
            window.defer(cx, move |window, cx| field.focus(window, cx));
        }
        let session = self.session.read(cx);
        let name = session
            .asking()
            .map_or_else(String::new, |server| server.name.clone());
        let note = session.way_note().map(|note| way_note(note, cx));
        let title = match request.kind {
            SecretKind::Password => strings::password_title(&name),
            SecretKind::Passphrase => strings::passphrase_title(&name),
        };
        let body = self.body(request, cx);
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Cancelled)));
        let confirm = ActionButton::new("dialog-confirm", strings::CONNECT, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        let view = cx.entity();
        let mut dialog = Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(Cancelled));
        });
        for block in note.into_iter().chain(body) {
            dialog = dialog.child(block);
        }
        div()
            .absolute()
            .inset_0()
            .child(dialog.buttons([confirm, cancel]))
    }
}

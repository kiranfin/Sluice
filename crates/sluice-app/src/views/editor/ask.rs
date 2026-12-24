//! The questions the editor asks itself: about unsaved text when it is closed, and about
//! characters the encoding of the file cannot hold.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};

use super::EditorView;
use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    strings, theme,
};

/// Wide enough for three buttons.
const WIDTH: f32 = 500.;

/// What the editor waits to hear.
pub(super) enum Ask {
    /// It is to be closed although something is not saved.
    Close,
    /// The file is Windows-1252, which lacks these characters.
    Utf8(Vec<char>),
}

#[derive(Debug, Clone, Copy)]
enum Answer {
    SaveAndClose,
    Discard,
    Utf8,
    Back,
}

impl EditorView {
    pub(super) fn ask(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &mut self.open {
            open.ask = Some(ask);
        }
        let focus = self.ask_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn answer(&mut self, answer: Answer, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.ask = None;
        // At once: what follows may open a question that remembers where the keyboard was.
        if let Some(code) = &open.code {
            code.state.update(cx, |state, cx| state.focus(window, cx));
        }
        match answer {
            Answer::SaveAndClose => self.save_and_close(window, cx),
            Answer::Discard => self.discard(window, cx),
            Answer::Utf8 => {
                let id = open.id;
                self.edits.update(cx, |edits, cx| edits.use_utf8(id, cx));
                self.save(window, cx);
                self.close_when_sent(cx);
            }
            Answer::Back => open.closing = false,
        }
        cx.notify();
    }

    /// The dialog over the editor, while a question waits.
    pub(super) fn question(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let open = self.open.as_ref()?;
        let wording = match open.ask.as_ref()? {
            Ask::Close => unsaved(self.edits.read(cx).item(open.id)?.name()),
            Ask::Utf8(missing) => unmappable(missing),
        };
        let buttons: Vec<ActionButton> = wording
            .buttons
            .into_iter()
            .map(|(id, label, kind, answer)| {
                ActionButton::new(id, label, kind).on_click(
                    cx.listener(move |this, _, window, cx| this.answer(answer, window, cx)),
                )
            })
            .collect();
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let dialog = Dialog::new(wording.title, &self.ask_focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer(Answer::Back, window, cx));
        });
        let dialog = wording
            .body
            .into_iter()
            .fold(dialog.width(WIDTH), |dialog, text| {
                dialog.child(div().text_color(muted).child(text))
            });
        Some(dialog.buttons(buttons).into_any_element())
    }
}

type Button = (&'static str, &'static str, ButtonKind, Answer);

/// The words of one question. Escape and the cross lead back to the text.
struct Wording {
    title: String,
    body: Vec<String>,
    /// The main one first.
    buttons: Vec<Button>,
}

fn unsaved(name: &str) -> Wording {
    let (main, label) = (ButtonKind::Primary, strings::SAVE_AND_CLOSE);
    let discard = ButtonKind::SecondaryDanger;
    let back = ButtonKind::Secondary;
    Wording {
        title: strings::unsaved_text_title(name),
        body: vec![strings::UNSAVED_TEXT_BODY.to_owned()],
        buttons: vec![
            ("dialog-confirm", label, main, Answer::SaveAndClose),
            ("dialog-discard", strings::DISCARD, discard, Answer::Discard),
            ("dialog-cancel", strings::RESUME, back, Answer::Back),
        ],
    }
}

fn unmappable(missing: &[char]) -> Wording {
    let (main, label) = (ButtonKind::Primary, strings::USE_UTF8);
    let back = ButtonKind::Secondary;
    Wording {
        title: strings::UNMAPPABLE_TITLE.to_owned(),
        body: vec![strings::unmappable(missing), strings::UTF8_MEANS.to_owned()],
        buttons: vec![
            ("dialog-confirm", label, main, Answer::Utf8),
            ("dialog-cancel", strings::BACK, back, Answer::Back),
        ],
    }
}

//! The questions the editor asks itself: about unsaved text when a file or all of them are
//! closed, and about characters the encoding of a file cannot hold.

mod list;
mod wording;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};
use sluice_core::ServerId;

use self::wording::{Answer, Wording, changed, several, unmappable, unsaved};
use super::EditorView;
use crate::{
    components::{ActionButton, Dialog},
    theme,
};

/// Wide enough for three buttons.
const WIDTH: f32 = 500.;
/// The list of several files needs a little more.
const WIDE: f32 = 560.;

/// What one file waits to hear.
pub(super) enum Ask {
    /// It is to be closed although something is not saved.
    Close,
    /// The file is Windows-1252, which lacks these characters.
    Utf8(Vec<char>),
    /// Another program has written the file of this PC, which saving would go over.
    Changed {
        /// The server the file was to be uploaded to.
        upload: Option<ServerId>,
    },
}

impl EditorView {
    /// Asks about the file `id`, which comes to the front for it.
    pub(super) fn ask(&mut self, id: u64, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.file_mut(id) {
            open.ask = Some(ask);
        }
        self.focus_question(window, cx);
    }

    pub(super) fn focus_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.ask_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn answer(&mut self, answer: Answer, window: &mut Window, cx: &mut Context<Self>) {
        self.closing_all = false;
        let Some(id) = self.front else {
            return;
        };
        let mut upload = None;
        if let Some(open) = self.file_mut(id) {
            if let Some(Ask::Changed { upload: wanted }) = open.ask.take() {
                upload = wanted;
            }
            // At once: what follows may open a question that remembers where the keyboard
            // was.
            if let Some(code) = &open.code {
                code.state.update(cx, |state, cx| state.focus(window, cx));
            }
        }
        match answer {
            Answer::SaveAndClose => self.save_and_close(id, window, cx),
            Answer::SaveAll => self.save_all_and_close(window, cx),
            Answer::Discard => self.discard(id, window, cx),
            Answer::DiscardAll => self.discard_all(window, cx),
            Answer::KeepBoth => self.write_anyway(id, true, upload, cx),
            Answer::Overwrite => self.write_anyway(id, false, upload, cx),
            Answer::Utf8 => {
                self.edits.update(cx, |edits, cx| edits.use_utf8(id, cx));
                self.save(id, window, cx);
                self.close_when_sent(cx);
            }
            Answer::Back => {
                if let Some(open) = self.file_mut(id) {
                    open.closing = false;
                }
            }
        }
        cx.notify();
    }

    fn wording(&self, cx: &Context<Self>) -> Option<Wording> {
        if self.closing_all {
            return Some(several(self.needing_word(cx).len()));
        }
        let open = self.front()?;
        let doc = self.edits.read(cx).doc(open.id)?;
        Some(match open.ask.as_ref()? {
            Ask::Close => unsaved(doc.name(), self.is_live(doc, cx)),
            Ask::Utf8(missing) => unmappable(missing),
            Ask::Changed { .. } => changed(doc.name()),
        })
    }

    /// The dialog over the editor, while a question waits.
    pub(super) fn question(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let wording = self.wording(cx)?;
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
        let width = if self.closing_all { WIDE } else { WIDTH };
        let dialog = dialog.width(width).live(wording.live);
        let dialog = if self.closing_all {
            dialog.child(self.unsaved_list(cx))
        } else {
            dialog
        };
        let dialog = wording.body.into_iter().fold(dialog, |dialog, text| {
            dialog.child(div().text_color(muted).child(text))
        });
        Some(dialog.buttons(buttons).into_any_element())
    }
}

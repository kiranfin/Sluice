//! Saving and closing. Nothing that was typed goes away without the user's word.

use gpui_kit::{Context, Window};

use super::{Ask, EditorEvent, EditorView};
use crate::{
    model::{EditState, NotSaved},
    strings,
};

impl EditorView {
    /// Sends the text, if there is something to send.
    pub(crate) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let (id, Some(code)) = (open.id, &open.code) else {
            return;
        };
        let stuck = self
            .edits
            .read(cx)
            .item(id)
            .is_some_and(|edit| matches!(edit.state, EditState::Failed(_) | EditState::Held));
        if open.ask.is_some() || !(code.dirty || stuck) {
            return;
        }
        let text = code.state.read(cx).value();
        let rope = code.state.read(cx).text().clone();
        let result = self
            .edits
            .update(cx, |edits, cx| edits.save_text(id, &text, cx));
        let Some(open) = &mut self.open else {
            return;
        };
        match result {
            Ok(()) => {
                open.trouble = None;
                // The draft went with the save.
                open.drafting = None;
                if let Some(code) = &mut open.code {
                    code.saved = rope;
                    code.dirty = false;
                }
            }
            Err(NotSaved::Unmappable(missing)) => self.ask(Ask::Utf8(missing), window, cx),
            Err(NotSaved::Copy) => {
                open.trouble = Some(strings::COPY_NOT_WRITTEN);
                open.closing = false;
            }
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    pub(super) fn save_and_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &mut self.open {
            open.closing = true;
        }
        self.save(window, cx);
        self.close_when_sent(cx);
    }

    /// Ends the edit that waits for the server to have its last save.
    pub(super) fn close_when_sent(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        if !open.closing || open.ask.is_some() {
            return;
        }
        // Typed on in the meantime: that is not saved, so it stays open.
        if open.code.as_ref().is_some_and(|code| code.dirty) {
            open.closing = false;
            return;
        }
        let Some(edit) = self.edits.read(cx).item(open.id) else {
            return;
        };
        match edit.state {
            EditState::Open if !edit.has_unsent() => {
                open.closing = false;
                self.end(cx);
            }
            // It stays open and says why.
            EditState::Failed(_) | EditState::Held | EditState::AwaitsRoot => open.closing = false,
            _ => {}
        }
    }

    /// What Escape, the cross and the button do: ends, after asking about unsaved text.
    pub(super) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.open.as_ref().and_then(|open| open.code.as_ref());
        if code.is_some_and(|code| code.dirty) {
            self.ask(Ask::Close, window, cx);
        } else {
            self.end(cx);
        }
    }

    /// Ends what is shown; `Edits` asks first if that would leave a save behind.
    fn end(&mut self, cx: &mut Context<Self>) {
        let shown = self.open.as_ref().map(|open| open.id);
        self.edits.update(cx, |edits, cx| match shown {
            Some(id) => edits.finish(id, cx),
            None => edits.dismiss_too_large(cx),
        });
    }

    /// Throws away what was typed since the last save, and ends the edit.
    pub(super) fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.drafting = None;
        open.closing = false;
        if let Some(code) = &mut open.code {
            // Back to what was saved, should the edit stay because that was never sent.
            let saved = code.saved.to_string();
            code.state
                .update(cx, |state, cx| state.set_value(saved, window, cx));
            code.dirty = false;
        }
        let id = open.id;
        self.edits.update(cx, |edits, cx| {
            edits.drop_draft(id);
            edits.finish(id, cx);
        });
    }

    pub(super) fn download(&mut self, cx: &mut Context<Self>) {
        self.end(cx);
        cx.emit(EditorEvent::Download);
    }
}

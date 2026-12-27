//! Saving, and leaving to the columns what the editor cannot do.

use gpui_kit::{Context, Window};
use sluice_core::Entry;

use super::{EditorEvent, EditorView, ask::Ask};
use crate::{
    model::{EditState, Edits, NotSaved},
    strings,
};

impl EditorView {
    /// Sends the text of a file, if there is something to send.
    pub(super) fn save(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let stuck = self
            .edits
            .read(cx)
            .item(id)
            .is_some_and(|edit| matches!(edit.state, EditState::Failed(_) | EditState::Held));
        let Some(open) = self.file(id).filter(|open| open.ask.is_none()) else {
            return;
        };
        let Some(code) = open.code.as_ref().filter(|code| code.dirty || stuck) else {
            return;
        };
        let text = code.state.read(cx).value();
        let rope = code.state.read(cx).text().clone();
        let result = self
            .edits
            .update(cx, |edits, cx| edits.save_text(id, &text, cx));
        let Some(open) = self.file_mut(id) else {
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
            Err(NotSaved::Unmappable(missing)) => self.ask(id, Ask::Utf8(missing), window, cx),
            Err(NotSaved::Copy) => {
                open.trouble = Some(strings::COPY_NOT_WRITTEN);
                open.closing = false;
            }
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    /// Leaves the download of a file the editor does not take to the columns.
    pub(super) fn download(&mut self, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        if let Some(file) = edits.too_large() {
            let event = EditorEvent::Download {
                server: file.server.clone(),
                remote: file.remote.clone(),
                file: Entry::file(file.remote.name(), file.size, None),
            };
            self.edits.update(cx, Edits::dismiss_too_large);
            return cx.emit(event);
        }
        let Some(edit) = self.front.and_then(|id| edits.item(id)) else {
            return;
        };
        let stamp = edit.stamp();
        let size = stamp.map_or(0, |stamp| stamp.size);
        let modified = stamp.and_then(|stamp| stamp.modified);
        let (id, event) = (
            edit.id,
            EditorEvent::Download {
                server: edit.server.clone(),
                remote: edit.remote.clone(),
                file: Entry::file(edit.name(), size, modified),
            },
        );
        self.end(id, cx);
        cx.emit(event);
    }
}

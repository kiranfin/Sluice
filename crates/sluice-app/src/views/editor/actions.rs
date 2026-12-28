//! Saving, and leaving to the columns what the editor cannot do.

use gpui_kit::{Context, Window, base::input::Rope};
use sluice_core::Entry;

use super::{EditorEvent, EditorView, ask::Ask};
use crate::{
    model::{Doc, Edits, NotSaved, TooLargeFile},
    strings,
};

impl EditorView {
    /// Saves the text of a file, if there is something to save.
    pub(super) fn save(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let stuck = self.edits.read(cx).doc(id).is_some_and(Doc::is_stuck);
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
        match result {
            Err(NotSaved::Unmappable(missing)) => self.ask(id, Ask::Utf8(missing), window, cx),
            result => self.saved(id, rope, &result, cx),
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    /// Takes note of what became of handing over a save.
    pub(super) fn saved(
        &mut self,
        id: u64,
        rope: Rope,
        result: &Result<(), NotSaved>,
        cx: &mut Context<Self>,
    ) {
        let local = self.edits.read(cx).local(id).is_some();
        let Some(open) = self.file_mut(id) else {
            return;
        };
        match result {
            Ok(()) => {
                open.trouble = None;
                // The draft went with the save.
                open.drafting = None;
                // Held against the disk again once it is written.
                open.saving = local;
                if let Some(code) = &mut open.code {
                    code.saved = rope;
                    code.dirty = false;
                }
            }
            Err(NotSaved::ChangedOutside) => self.ask_changed(id, None, cx),
            // Asked about before it comes here.
            Err(NotSaved::Unmappable(_)) => {}
            Err(NotSaved::Copy) => {
                open.trouble = Some(strings::COPY_NOT_WRITTEN.get());
                open.closing = false;
            }
        }
    }

    /// Leaves the download of a file the editor does not take to the columns.
    pub(super) fn download(&mut self, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        if let Some(refused) = edits.too_large() {
            let TooLargeFile::Server { server, remote, .. } = &refused.file else {
                return;
            };
            let event = EditorEvent::Download {
                server: server.clone(),
                remote: remote.clone(),
                file: Entry::file(remote.name(), refused.size, None),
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

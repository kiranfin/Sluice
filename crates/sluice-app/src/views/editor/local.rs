//! What is different about a file of this PC: it is read again when another program writes
//! it, saving may have to ask about that, and it can be sent to the server of its folder.

use gpui_kit::{Context, Window, base::input::Rope};
use sluice_core::ServerId;

use super::{EditorEvent, EditorView, ask::Ask};
use crate::{
    model::{Doc, Outside, Page, UploadTarget},
    strings,
};

impl EditorView {
    /// Where the file in front could be uploaded to.
    pub(super) fn upload_target(&self, id: u64, cx: &Context<Self>) -> Option<UploadTarget> {
        let edits = self.edits.read(cx);
        let path = edits.doc(id).and_then(Doc::local_path)?;
        self.saves.read(cx).upload_target(path, cx)
    }

    /// Holds what was saved of a file of this PC against what has reached the disk, once a
    /// save is through: after a failed one the text is not saved after all.
    pub(super) fn settle_local(&mut self, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        for open in self.open.iter_mut().filter(|open| open.saving) {
            let Some(edit) = edits.local(open.id).filter(|edit| !edit.is_writing()) else {
                continue;
            };
            open.saving = false;
            if let (Some(code), Some(Page::Text(file))) = (&mut open.code, edit.page()) {
                code.saved = Rope::from(file.text.as_str());
                code.dirty = *code.state.read(cx).text() != code.saved;
            }
        }
    }

    /// Takes what other programs wrote into the files that hold nothing unsaved.
    pub(super) fn reload_untouched(&mut self, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        let untouched = |open: &&super::files::Open| {
            let Some(edit) = edits.local(open.id) else {
                return false;
            };
            let changed = matches!(edit.outside(), Some(Outside::Changed(..)));
            let dirty = match &open.code {
                Some(code) => code.dirty,
                None => edit.has_draft(),
            };
            changed && !dirty && !open.saving && !edit.is_writing() && open.ask.is_none()
        };
        let ids: Vec<u64> = self
            .open
            .iter()
            .filter(untouched)
            .map(|open| open.id)
            .collect();
        for id in ids {
            self.edits
                .update(cx, |edits, cx| edits.take_outside(id, cx));
        }
    }

    /// Takes what the other program wrote, for the button that says so.
    pub(super) fn reload_outside(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.file_mut(id) {
            open.drafting = None;
        }
        self.edits
            .update(cx, |edits, cx| edits.take_outside(id, cx));
        self.take_keyboard(window, cx);
    }

    pub(super) fn compare(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(code) = self.file(id).and_then(|open| open.code.as_ref()) else {
            return;
        };
        let text = code.state.read(cx).value();
        if let Some(versions) = self.edits.read(cx).compare_local(id, &text) {
            cx.emit(EditorEvent::Differences(versions));
        }
    }

    /// Asks what becomes of a save that would go over what another program wrote; `upload`
    /// is where the file was to go.
    pub(super) fn ask_changed(
        &mut self,
        id: u64,
        upload: Option<ServerId>,
        cx: &mut Context<Self>,
    ) {
        self.turn_to(id, cx);
        self.away = false;
        if let Some(open) = self.file_mut(id) {
            open.ask = Some(Ask::Changed { upload });
        }
        self.ask_waiting = true;
        cx.notify();
    }

    /// Writes the text of the editor in spite of the change, over it or into a file beside.
    pub(super) fn write_anyway(
        &mut self,
        id: u64,
        beside: bool,
        upload: Option<ServerId>,
        cx: &mut Context<Self>,
    ) {
        let Some(code) = self.file(id).and_then(|open| open.code.as_ref()) else {
            return;
        };
        let (text, rope) = {
            let state = code.state.read(cx);
            (state.value(), state.text().clone())
        };
        let result = self.edits.update(cx, |edits, cx| {
            edits.upload_after_save(id, upload);
            if beside {
                edits.keep_both_local(id, &text, cx)
            } else {
                edits.overwrite_local(id, &text, cx)
            }
        });
        self.saved(id, rope, &result, cx);
    }

    /// What "Speichern und hochladen" does.
    pub(super) fn save_and_upload(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.upload_target(id, cx) else {
            return;
        };
        self.save(id, window, cx);
        // A question about the save comes first, and takes the upload along.
        if let Some(open) = self.file_mut(id)
            && let Some(ask) = &mut open.ask
        {
            if let Ask::Changed { upload } = ask {
                *upload = Some(target.server);
            }
            return;
        }
        if self.file(id).is_some_and(|open| open.trouble.is_some()) {
            return;
        }
        let server = target.server.clone();
        let result = self
            .edits
            .update(cx, |edits, cx| edits.upload_local(id, server, cx));
        if result.is_err() {
            self.ask_changed(id, Some(target.server), cx);
        }
    }

    /// The bar above a file that another program has changed or removed.
    pub(super) fn outside_words(outside: &Outside) -> &'static str {
        match outside {
            Outside::Changed(..) => strings::CHANGED_OUTSIDE.get(),
            Outside::Gone => strings::GONE_OUTSIDE.get(),
        }
    }
}

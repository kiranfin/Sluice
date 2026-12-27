//! Writing a file of this PC: first the text is kept as a draft, then the file itself is
//! written, then the draft goes. What breaks off halfway can be brought back.

use std::path::PathBuf;

use gpui_kit::Context;
use jiff::tz::TimeZone;
use sluice_core::{FileState, ServerId, TextFile};

use super::{
    super::edits::{EditorWish, Edits, NotSaved, Page},
    LocalEdit, Outside, SavedHere,
    disk::{self, Refused},
    item::{Pending, Standing},
};
use crate::{format, model::now, strings};

impl Edits {
    /// Writes `text` into the file, in the encoding it had. While a save is under way the
    /// new one follows it.
    pub(crate) fn save_local(
        &mut self,
        id: u64,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        if matches!(
            self.local(id).and_then(LocalEdit::outside),
            Some(Outside::Changed(..))
        ) {
            return Err(NotSaved::ChangedOutside);
        }
        self.queue_local(id, text, false, cx)
    }

    /// Writes `text` over what another program wrote, which the user wants gone.
    pub fn overwrite_local(
        &mut self,
        id: u64,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        if let Some(edit) = self.local_mut(id)
            && let Some(Outside::Changed(_, state)) = &edit.outside
        {
            edit.seen = Some(*state);
            edit.outside = None;
        }
        self.queue_local(id, text, false, cx)
    }

    /// Writes `text` into a new file beside, and the editor goes on with that one.
    pub fn keep_both_local(
        &mut self,
        id: u64,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        self.queue_local(id, text, true, cx)
    }

    fn queue_local(
        &mut self,
        id: u64,
        text: &str,
        beside: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        let Some(edit) = self.local_mut(id) else {
            return Ok(());
        };
        let Some(Page::Text(file)) = &edit.page else {
            return Ok(());
        };
        let bytes = file
            .format
            .encode(text)
            .map_err(|missing| NotSaved::Unmappable(missing.0))?;
        edit.workspace.keep_draft(text).map_err(|error| {
            tracing::error!(%error, "a draft was not written");
            NotSaved::Copy
        })?;
        edit.pending = Some(Pending {
            text: text.to_owned(),
            bytes,
            beside,
        });
        if !edit.writing {
            self.write_local(id, cx);
        }
        Ok(())
    }

    fn write_local(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        let Some(Pending {
            text,
            bytes,
            beside,
        }) = edit.pending.take()
        else {
            return;
        };
        edit.writing = true;
        edit.failed = None;
        edit.said = None;
        let (path, seen) = (edit.path.clone(), edit.seen);
        let write = cx.background_executor().spawn(async move {
            if beside {
                disk::save_beside(&path, &bytes)
            } else {
                disk::save(path, &bytes, seen)
            }
        });
        cx.spawn(async move |this, cx| {
            let result = write.await;
            // The edits are gone when the window closes; the draft stays then.
            this.update(cx, |this, cx| this.written(id, text, result, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn written(
        &mut self,
        id: u64,
        text: String,
        result: Result<(PathBuf, FileState), Refused>,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        edit.writing = false;
        match result {
            Ok((path, state)) => Self::arrived_in_file(edit, text, path, state),
            Err(Refused::Changed(content, state)) => {
                edit.outside = Some(Outside::Changed(content, state));
                edit.pending = None;
                cx.emit(EditorWish::Changed(id));
            }
            Err(Refused::Unwritten(error)) => {
                tracing::warn!(%error, "a file was not written");
                edit.failed = Some(strings::unwritten(&error).into());
                edit.pending = None;
                edit.then_upload = None;
            }
        }
        if edit.pending.is_some() {
            return self.write_local(id, cx);
        }
        let upload = edit
            .then_upload
            .take_if(|_| edit.outside.is_none())
            .map(|server| SavedHere {
                server,
                path: edit.path.clone(),
            });
        if let Some(upload) = upload {
            cx.emit(upload);
        }
        if self
            .local(id)
            .is_some_and(|edit| edit.standing == Standing::Ending)
        {
            self.drop_local(id);
        }
        cx.notify();
    }

    fn arrived_in_file(edit: &mut LocalEdit, text: String, path: PathBuf, state: FileState) {
        let beside = path != edit.path;
        edit.path = path;
        edit.seen = Some(state);
        edit.outside = None;
        edit.said = Some(if beside {
            strings::saved_as(edit.name()).into()
        } else {
            strings::saved_at(&format::clock(now(), &TimeZone::system())).into()
        });
        // Typed on in the meantime: that text is not in the file and stays kept.
        if edit.draft().as_ref() == Some(&text) {
            edit.workspace.drop_draft();
        }
        if let Some(Page::Text(file)) = &edit.page {
            let format = file.format;
            edit.page = Some(Page::Text(TextFile { text, format }.into()));
        }
        edit.save_record();
    }

    /// Sends the file as it is on this PC to `server`, once any save under way is through.
    pub fn upload_local(
        &mut self,
        id: u64,
        server: ServerId,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        let Some(edit) = self.local_mut(id) else {
            return Ok(());
        };
        if matches!(edit.outside, Some(Outside::Changed(..))) {
            return Err(NotSaved::ChangedOutside);
        }
        if edit.writing || edit.pending.is_some() {
            edit.then_upload = Some(server);
        } else {
            let path = edit.path.clone();
            cx.emit(SavedHere { server, path });
        }
        Ok(())
    }

    /// Remembers that the next save goes to `server` too; `None` forgets it.
    pub fn upload_after_save(&mut self, id: u64, server: Option<ServerId>) {
        if let Some(edit) = self.local_mut(id) {
            edit.then_upload = server;
        }
    }
}

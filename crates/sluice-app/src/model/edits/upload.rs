//! Sending saves to the server, and what the user decides when that needs them.

use std::sync::Arc;

use gpui_kit::Context;
use sluice_core::FileState;
use sluice_remote::{Job, Receipt, RemoteError, Writing};

use super::{EditState, Edits, Uploaded};
use crate::{
    model::{SudoProblem, now},
    strings,
};

/// How many names beside a file are tried before giving up.
const MOST_BESIDE: u32 = 100;

impl Edits {
    /// Sends the copy as it is now.
    pub fn upload(&mut self, id: u64, cx: &mut Context<Self>) {
        let keep = self
            .item(id)
            .and_then(|edit| self.catalog.read(cx).keeper(&edit.server));
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        let Some(files) = edit.files.clone() else {
            return;
        };
        if matches!(edit.state, EditState::Uploading | EditState::Downloading) {
            return;
        }
        let Some(sent) = FileState::read(&edit.file()) else {
            edit.state = EditState::Failed(strings::COPY_GONE.into());
            cx.notify();
            return;
        };
        let from = match edit.to_send() {
            Ok(from) => from,
            Err(error) => {
                tracing::error!(%error, "a copy cannot be read for sending");
                edit.state = EditState::Failed(strings::COPY_NOT_WRITTEN.into());
                cx.notify();
                return;
            }
        };
        if let Some(watch) = &mut edit.watch {
            watch.handle(sent);
        }
        edit.state = EditState::Uploading;
        edit.control = Arc::default();
        let job = Job::Upload {
            from,
            to: edit.target(),
            writing: edit.writing,
            replace: edit.replace(),
            keep,
        };
        let work = files.transfer(job, Arc::clone(&edit.control));
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // The edits are gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.sent(id, sent, &result, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn sent(
        &mut self,
        id: u64,
        sent: FileState,
        result: &Result<Receipt, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(receipt) => self.arrived(id, sent, receipt, cx),
            Err(error) => {
                if self.refused(id, error, cx) {
                    return self.upload(id, cx);
                }
            }
        }
        match self.item(id) {
            // Saved again while the last one was on its way. Other editors are watched for
            // that; the built-in one is not, and an ending edit is no longer watched.
            Some(edit)
                if (edit.ending || edit.built_in)
                    && edit.state == EditState::Open
                    && edit.has_unsent() =>
            {
                return self.upload(id, cx);
            }
            Some(edit) if edit.ending => self.ended(id, cx),
            _ => {}
        }
        cx.notify();
    }

    fn arrived(&mut self, id: u64, sent: FileState, receipt: &Receipt, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.remote = edit.target();
        edit.beside = None;
        edit.expected = Some(receipt.server);
        edit.uploaded = Some(sent);
        edit.uploaded_at = Some(now());
        edit.unkept = receipt.unkept;
        edit.state = EditState::Open;
        edit.save();
        cx.emit(Uploaded {
            server: edit.server.clone(),
        });
    }

    /// Notes why a save did not arrive. True if it is to be sent again at once.
    fn refused(&mut self, id: u64, error: &RemoteError, cx: &mut Context<Self>) -> bool {
        if let Some(problem) = SudoProblem::of(error) {
            self.ask_sudo(id, problem, cx);
            return false;
        }
        let may_root = self.offers_root(id, cx);
        let Some(edit) = self.item_mut(id) else {
            return false;
        };
        edit.state = match error {
            RemoteError::Changed(found) => match edit.beside {
                // That name is taken too: the next one.
                Some(number) if number < MOST_BESIDE => {
                    edit.beside = Some(number + 1);
                    edit.state = EditState::Held;
                    return true;
                }
                _ => {
                    edit.beside = None;
                    EditState::Conflict(*found)
                }
            },
            RemoteError::NeedsDirectWrite(reason) => EditState::AwaitsDirect(*reason),
            RemoteError::PermissionDenied if may_root => EditState::AwaitsRoot,
            error => {
                tracing::warn!(%error, name = edit.name(), "uploading a save failed");
                EditState::Failed(strings::transfer_error(error))
            }
        };
        false
    }

    /// Replaces the changed server file after all.
    pub fn overwrite(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        if let EditState::Conflict(found) = edit.state {
            edit.expected = found;
            edit.state = EditState::Held;
            self.upload(id, cx);
        }
    }

    /// Leaves the server file and puts the user's version beside it. Saves then go there.
    pub fn keep_both(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.beside = Some(2);
        edit.state = EditState::Held;
        self.upload(id, cx);
    }

    /// Writes into the server file itself, from now on for this edit.
    pub fn write_directly(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.writing = Writing::Direct;
        edit.state = EditState::Held;
        self.upload(id, cx);
    }

    /// Does not upload for now; the next save asks again.
    pub fn hold(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(edit) = self.item_mut(id) {
            edit.beside = None;
            edit.state = EditState::Held;
            cx.notify();
        }
    }
}

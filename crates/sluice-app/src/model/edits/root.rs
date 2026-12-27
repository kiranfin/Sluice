//! Edits that need `sudo`: the user's word for it, and what waits for the password. The word
//! counts for one edit until it is closed.

use std::sync::Arc;

use gpui_kit::{App, Context};
use sluice_core::Protocol;
use sluice_remote::{RemoteError, Writing};

use super::{EditState, Edits};
use crate::{
    model::{RootJob, SudoAsk, SudoProblem},
    strings,
};

impl Edits {
    /// Whether `sudo` could help with an edit: its server has a shell, and it does not use
    /// `sudo` yet.
    #[must_use]
    pub fn offers_root(&self, id: u64, cx: &App) -> bool {
        let Some(edit) = self.item(id) else {
            return false;
        };
        let server = self.catalog.read(cx).server(&edit.server);
        edit.writing != Writing::Root
            && server.is_some_and(|server| server.protocol == Protocol::Sftp)
    }

    /// Goes on with `sudo`: sends what waits, or fetches what could not be read. Also the
    /// next try once the password is known.
    pub fn use_root(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.writing = Writing::Root;
        edit.save();
        if edit.uploaded.is_none() {
            self.fetch(id, cx);
        } else {
            edit.state = EditState::Held;
            self.upload(id, cx);
        }
    }

    /// The user gives `sudo` nothing. A save stays unsent, and a file that never arrived is
    /// given up unless the editor shows it.
    pub fn decline_root(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        if edit.state != EditState::AwaitsRoot {
            return;
        }
        match (edit.uploaded.is_some(), edit.built_in) {
            // The editor keeps offering it above the text.
            (true, true) => {}
            (true, false) => {
                let denied = strings::transfer_error(&RemoteError::PermissionDenied);
                edit.state = EditState::Failed(denied);
            }
            (false, true) => {
                edit.state = EditState::Open;
                edit.writing = Writing::Beside;
            }
            (false, false) => self.forget(id),
        }
        cx.notify();
    }

    /// Notes that an edit cannot go on without `sudo`, and says what is missing.
    pub(super) fn ask_sudo(&mut self, id: u64, problem: SudoProblem, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.state = EditState::AwaitsRoot;
        // An edit that is ending leaves before anybody could answer.
        if let (false, Some(files)) = (edit.ending, &edit.files) {
            cx.emit(SudoAsk {
                job: RootJob::Edit(id),
                server: edit.server.clone(),
                files: Arc::clone(files),
                problem,
            });
        }
    }
}

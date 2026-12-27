//! Fetching a server file, which is how every edit starts.

use std::sync::Arc;

use gpui_kit::Context;
use sluice_core::{EditWith, FileState, Opening, RemotePath, SaveWatch, ServerId, check_name};
use sluice_remote::{Job, Receipt, RemoteError, RemoteFs};

use super::{Edit, EditState, EditorWish, Edits, Page, TooLarge, workspace::Workspace};
use crate::{model::SudoProblem, strings};

/// The most files that open with one command, so that a slip does not fetch a whole folder.
pub const MOST_AT_ONCE: usize = 10;

impl Edits {
    /// Like [`Self::open`] for each of `chosen`, but not for more than a few.
    pub fn open_several(
        &mut self,
        owner: &(ServerId, String),
        files: &Arc<dyn RemoteFs>,
        chosen: Vec<(RemotePath, u64)>,
        cx: &mut Context<Self>,
    ) {
        let left = chosen.len().saturating_sub(MOST_AT_ONCE);
        for (remote, size) in chosen.into_iter().take(MOST_AT_ONCE) {
            self.open(owner.clone(), Arc::clone(files), remote, size, cx);
        }
        if left == 0 {
            return;
        }
        if self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn {
            cx.emit(EditorWish::LeftClosed(left));
        } else {
            self.tell(strings::opened_only(MOST_AT_ONCE, left), cx);
        }
    }

    /// Fetches the file `remote` of `size` bytes and opens it where the settings say. A file
    /// that is already there is only opened again.
    pub fn open(
        &mut self,
        owner: (ServerId, String),
        files: Arc<dyn RemoteFs>,
        remote: RemotePath,
        size: u64,
        cx: &mut Context<Self>,
    ) {
        if let Some(edit) = self.edit_of(&owner.0, &remote) {
            let (id, built_in) = (edit.id, edit.built_in);
            edit.ending = false;
            edit.files = Some(files);
            self.reopen(id, cx);
            if built_in {
                cx.emit(EditorWish::Show(id));
            }
            return;
        }
        let built_in = self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn;
        if built_in && Opening::of(size) == Opening::Refused {
            self.too_large
                .push(TooLarge::new(owner, files, remote, size));
            return cx.notify();
        }
        self.start(owner, files, remote, built_in, cx);
    }

    /// Like [`Self::open`], but with the other program, whatever the settings say.
    pub fn open_outside(
        &mut self,
        owner: (ServerId, String),
        files: Arc<dyn RemoteFs>,
        remote: RemotePath,
        size: u64,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.edit_of(&owner.0, &remote) else {
            return self.start(owner, files, remote, false, cx);
        };
        // The editor closes while a last save still travels; such an edit changes over.
        let (id, built_in) = (edit.id, edit.built_in);
        edit.ending = false;
        edit.files = Some(Arc::clone(&files));
        if built_in {
            return self.hand_over(id, cx);
        }
        self.open(owner, files, remote, size, cx);
    }

    /// The edit the file `remote` of `server` already has.
    fn edit_of(&mut self, server: &ServerId, remote: &RemotePath) -> Option<&mut Edit> {
        let same = |edit: &&mut Edit| edit.server == *server && edit.remote == *remote;
        self.list.iter_mut().find(same)
    }

    /// A new edit of a file that has none.
    pub(super) fn start(
        &mut self,
        owner: (ServerId, String),
        files: Arc<dyn RemoteFs>,
        remote: RemotePath,
        built_in: bool,
        cx: &mut Context<Self>,
    ) {
        if let Err(problem) = check_name(remote.name()) {
            let problem = strings::name_error(problem);
            return self.tell(strings::not_opened(remote.name(), problem.get()), cx);
        }
        let workspace = match Workspace::create(self.services.store.folder()) {
            Ok(workspace) => workspace,
            Err(error) => {
                tracing::error!(%error, "no folder for the copy");
                return self.tell(
                    strings::not_opened(remote.name(), strings::NO_COPY.get()),
                    cx,
                );
            }
        };
        self.next_id += 1;
        let mut edit = Edit::new(self.next_id, workspace, owner, remote);
        edit.files = Some(files);
        edit.built_in = built_in;
        self.list.push(edit);
        self.fetch(self.next_id, cx);
        if built_in {
            cx.emit(EditorWish::Show(self.next_id));
        }
    }

    fn reopen(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item(id) else {
            return;
        };
        match edit.state {
            EditState::Downloading => {}
            // The question about it is already open.
            EditState::AwaitsRoot if !edit.has_arrived() => {}
            EditState::Left | EditState::Parked => self.take_up(id, cx),
            _ if edit.built_in => match edit.page {
                // Nothing came the last time, so there is no copy to show.
                Some(Page::Unloaded(_)) => self.fetch(id, cx),
                Some(Page::Denied) => {}
                _ => self.show_copy(id, cx),
            },
            _ => self.launch(id, cx),
        }
    }

    /// Fetches the copy of an edit, the first time or once more.
    pub(super) fn fetch(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        let Some(files) = edit.files.clone() else {
            return;
        };
        edit.state = EditState::Downloading;
        edit.page = edit.built_in.then_some(Page::Loading);
        edit.control = Arc::default();
        edit.save();
        let job = Job::Download {
            from: edit.remote.clone(),
            to: edit.file(),
            root: edit.uses_root(),
        };
        let work = files.transfer(job, Arc::clone(&edit.control));
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // The edits are gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.downloaded(id, &result, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn downloaded(
        &mut self,
        id: u64,
        result: &Result<Receipt, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = result
            && self.locked(id, error, cx)
        {
            return;
        }
        // Cancelled edits are already gone.
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        let problem = match (result, FileState::read(&edit.file())) {
            (Ok(receipt), Some(copy)) => return self.arrived_here(id, receipt, copy, cx),
            (Err(error), _) => {
                tracing::warn!(%error, name = edit.name(), "download for editing failed");
                strings::transfer_error(error)
            }
            (Ok(_), None) => strings::NO_COPY.into(),
        };
        if edit.built_in {
            // The editor says why and offers another try.
            edit.state = EditState::Open;
            edit.page = Some(Page::Unloaded(problem));
            return cx.notify();
        }
        let notice = strings::not_opened(edit.name(), &problem);
        self.forget(id);
        self.tell(notice, cx);
    }

    /// Takes a file that only `sudo` may read, if that is why it did not arrive. The
    /// built-in editor says so on its page; for another program it is a question.
    fn locked(&mut self, id: u64, error: &RemoteError, cx: &mut Context<Self>) -> bool {
        let problem = SudoProblem::of(error);
        let denied = matches!(error, RemoteError::PermissionDenied) && self.offers_root(id, cx);
        if problem.is_none() && !denied {
            return false;
        }
        let Some(edit) = self.item_mut(id) else {
            return false;
        };
        edit.page = edit.built_in.then_some(Page::Denied);
        match problem {
            Some(problem) => self.ask_sudo(id, problem, cx),
            None if edit.built_in => edit.state = EditState::Open,
            None => edit.state = EditState::AwaitsRoot,
        }
        cx.notify();
        true
    }

    /// The copy is on this PC: into the editor with it.
    fn arrived_here(
        &mut self,
        id: u64,
        receipt: &Receipt,
        copy: FileState,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.state = EditState::Open;
        edit.expected = Some(receipt.server);
        edit.uploaded = Some(copy);
        edit.save();
        if edit.built_in {
            return self.show_copy(id, cx);
        }
        edit.watch = Some(SaveWatch::new(copy));
        self.launch(id, cx);
        self.watch(cx);
        cx.notify();
    }
}

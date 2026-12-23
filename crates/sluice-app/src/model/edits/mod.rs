//! The server files that are open in an editor, of every tab together.

mod end;
mod item;
mod upload;
mod watch;
mod workspace;

use std::sync::Arc;

use gpui_kit::{Context, Entity, EventEmitter, SharedString};
use sluice_core::{FileState, Launch, RemotePath, SaveWatch, ServerId, check_name};
use sluice_remote::{Job, Receipt, RemoteError, RemoteFs};

pub use item::{Edit, EditState};

use self::workspace::{Workspace, leftovers};
use super::Catalog;
use crate::{services::Services, strings};

/// A save has arrived on a server.
pub struct Uploaded {
    /// The server it is on.
    pub server: ServerId,
}

/// What the edits wait for the user to decide, by the id of the edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditQuestion {
    /// The server file changed in the meantime.
    Conflict(u64),
    /// The folder takes no temporary file.
    Direct(u64),
    /// Ending it would leave changes that are not on the server.
    Finish(u64),
    /// An earlier run left changes behind.
    Leftover(u64),
}

/// All files that are edited.
pub struct Edits {
    services: Services,
    catalog: Entity<Catalog>,
    list: Vec<Edit>,
    next_id: u64,
    watching: bool,
    /// The edit the user wants to end although it holds changes.
    finishing: Option<u64>,
    /// Something that went wrong, until the user closes it.
    notice: Option<SharedString>,
}

impl EventEmitter<Uploaded> for Edits {}

impl Edits {
    /// Starts with what an earlier run left behind.
    #[must_use]
    pub fn new(services: Services, catalog: Entity<Catalog>) -> Self {
        let left = leftovers(services.store.folder());
        let list: Vec<Edit> = (1..)
            .zip(left)
            .map(|(id, (workspace, record))| Edit::left(id, workspace, record))
            .collect();
        Self {
            next_id: list.len() as u64,
            services,
            catalog,
            list,
            watching: false,
            finishing: None,
            notice: None,
        }
    }

    /// Every edit, oldest first.
    #[must_use]
    pub fn items(&self) -> &[Edit] {
        &self.list
    }

    /// One edit.
    #[must_use]
    pub fn item(&self, id: u64) -> Option<&Edit> {
        self.list.iter().find(|edit| edit.id == id)
    }

    /// The edit of this server file, while the editor has it.
    #[must_use]
    pub fn open_at(&self, server: &ServerId, path: &RemotePath) -> Option<u64> {
        let holds = |edit: &&Edit| edit.is_open() && edit.server == *server && edit.remote == *path;
        self.list.iter().find(holds).map(|edit| edit.id)
    }

    /// The files of `server` the editor has.
    pub fn open_on<'a>(&'a self, server: &'a ServerId) -> impl Iterator<Item = &'a Edit> {
        let on = move |edit: &&Edit| edit.is_open() && edit.server == *server;
        self.list.iter().filter(on)
    }

    /// Something that went wrong, for the user.
    #[must_use]
    pub fn notice(&self) -> Option<&SharedString> {
        self.notice.as_ref()
    }

    /// The user has read it.
    pub fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        cx.notify();
    }

    fn tell(&mut self, notice: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.notice = Some(notice.into());
        cx.notify();
    }

    fn item_mut(&mut self, id: u64) -> Option<&mut Edit> {
        self.list.iter_mut().find(|edit| edit.id == id)
    }

    /// Fetches the file `remote` and opens it in the editor. A file that is already there is
    /// only opened again.
    pub fn open(
        &mut self,
        (server, name): (ServerId, String),
        files: Arc<dyn RemoteFs>,
        remote: RemotePath,
        cx: &mut Context<Self>,
    ) {
        let same = |edit: &&mut Edit| edit.server == server && edit.remote == remote;
        if let Some(edit) = self.list.iter_mut().find(same) {
            let id = edit.id;
            edit.ending = false;
            edit.files = Some(files);
            return self.reopen(id, cx);
        }
        if let Err(problem) = check_name(remote.name()) {
            let problem = strings::name_error(problem);
            return self.tell(strings::not_opened(remote.name(), problem), cx);
        }
        let workspace = match Workspace::create(self.services.store.folder()) {
            Ok(workspace) => workspace,
            Err(error) => {
                tracing::error!(%error, "no folder for the copy");
                return self.tell(strings::not_opened(remote.name(), strings::NO_COPY), cx);
            }
        };
        self.next_id += 1;
        let mut edit = Edit::new(self.next_id, workspace, (server, name), remote);
        edit.files = Some(files);
        self.download(edit, cx);
    }

    fn reopen(&mut self, id: u64, cx: &mut Context<Self>) {
        match self.item(id).map(|edit| &edit.state) {
            None | Some(EditState::Downloading) => {}
            Some(EditState::Left | EditState::Parked) => self.take_up(id, cx),
            Some(_) => self.launch(id, cx),
        }
    }

    /// Lists the edit and fetches its copy.
    fn download(&mut self, edit: Edit, cx: &mut Context<Self>) {
        let Some(files) = edit.files.clone() else {
            return;
        };
        edit.save();
        let id = edit.id;
        let job = Job::Download {
            from: edit.remote.clone(),
            to: edit.file(),
        };
        let work = files.transfer(job, Arc::clone(&edit.control));
        self.list.push(edit);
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
        // Cancelled edits are already gone.
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        let copy = FileState::read(&edit.file());
        let problem = match (result, copy) {
            (Ok(receipt), Some(copy)) => {
                edit.state = EditState::Open;
                edit.expected = Some(receipt.server);
                edit.uploaded = Some(copy);
                edit.watch = Some(SaveWatch::new(copy));
                edit.save();
                self.launch(id, cx);
                self.watch(cx);
                cx.notify();
                return;
            }
            (Err(error), _) => {
                tracing::warn!(%error, name = edit.name(), "download for editing failed");
                strings::transfer_error(error)
            }
            (Ok(_), None) => strings::NO_COPY.into(),
        };
        let notice = strings::not_opened(edit.name(), &problem);
        self.forget(id);
        self.tell(notice, cx);
    }

    /// Takes the edit out and deletes its copy.
    fn forget(&mut self, id: u64) {
        if let Some(index) = self.list.iter().position(|edit| edit.id == id) {
            self.list.remove(index).workspace.remove();
        }
    }

    fn launch(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item(id) else {
            return;
        };
        let chosen = self.catalog.read(cx).settings().editor.clone();
        // Decided by the name of the copy, which is what Windows gets to see.
        let launch = Launch::of(&edit.copy, chosen.as_deref());
        if let Err(error) = self.services.editor.open(&edit.file(), &launch) {
            tracing::error!(%error, "the editor did not start");
            let notice = strings::editor_failed(edit.name());
            self.tell(notice, cx);
        }
    }

    /// Gives the edits of `server` this connection, and continues those that waited for one.
    pub fn attach(&mut self, server: &ServerId, files: &Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        let mut waiting = Vec::new();
        for edit in &mut self.list {
            if edit.server == *server && edit.state != EditState::Left {
                edit.files = Some(Arc::clone(files));
                if edit.state == EditState::Parked {
                    waiting.push(edit.id);
                }
            }
        }
        for id in waiting {
            self.take_up(id, cx);
        }
    }

    /// Continues what an earlier run left: into the editor, and up to the server.
    fn take_up(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.state = EditState::Open;
        edit.watch = edit.uploaded.map(SaveWatch::new);
        self.launch(id, cx);
        self.upload(id, cx);
        self.watch(cx);
        cx.notify();
    }

    /// A file or folder of `server` got another name.
    pub fn renamed(
        &mut self,
        server: &ServerId,
        from: &RemotePath,
        to: &RemotePath,
        cx: &mut Context<Self>,
    ) {
        for edit in &mut self.list {
            if edit.server != *server {
                continue;
            }
            if let Some(moved) = edit.remote.moved(from, to) {
                edit.remote = moved;
                edit.save();
                cx.notify();
            }
        }
    }
}

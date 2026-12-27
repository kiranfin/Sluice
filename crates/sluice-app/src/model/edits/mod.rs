//! The server files that are open in an editor, of every tab together.

mod built_in;
mod compare;
mod download;
mod end;
mod item;
mod root;
mod upload;
mod watch;
mod workspace;

use std::sync::Arc;

use gpui_kit::{Context, Entity, EventEmitter, SharedString};
use sluice_core::{Launch, RemotePath, SaveWatch, ServerId};
use sluice_remote::RemoteFs;

use built_in::TooLarge;
pub use built_in::{NotSaved, Page};
pub use download::MOST_AT_ONCE;
pub use item::{Edit, EditState};

pub(super) use self::workspace::Workspace;
use self::workspace::leftovers;
use super::{Catalog, SudoAsk};
use crate::{services::Services, strings};

/// A save has arrived on a server.
pub struct Uploaded {
    /// The server it is on.
    pub server: ServerId,
}

/// What the user asked the built-in editor for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorWish {
    /// Put this edit in front.
    Show(u64),
    /// This many of the chosen files stayed closed, being too many at once.
    LeftClosed(usize),
}

/// What the edits wait for the user to decide, by the id of the edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditQuestion {
    /// The server file changed in the meantime.
    Conflict(u64),
    /// The folder takes no temporary file.
    Direct(u64),
    /// Only `sudo` could go on, with a file for another program.
    Root(u64),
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
    /// The edits the user wants to end although they hold changes, the next one first.
    finishing: Vec<u64>,
    /// Something that went wrong, until the user closes it.
    notice: Option<SharedString>,
    /// The files the built-in editor has just refused, the next one first.
    too_large: Vec<TooLarge>,
}

impl EventEmitter<EditorWish> for Edits {}
impl EventEmitter<Uploaded> for Edits {}
impl EventEmitter<SudoAsk> for Edits {}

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
            finishing: Vec::new(),
            notice: None,
            too_large: Vec::new(),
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
        if edit.built_in {
            self.take_up_in_editor(id, cx);
        } else {
            edit.state = EditState::Open;
            edit.watch = edit.uploaded.map(SaveWatch::new);
            self.launch(id, cx);
            self.upload(id, cx);
            self.watch(cx);
        }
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

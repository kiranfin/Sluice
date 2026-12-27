//! Files of this PC that are open in an editor. They have no copy: the file itself is read
//! and written, and only unsaved text is kept in a workspace, so that a crash does not lose
//! it.

mod disk;
mod doc;
mod item;
mod save;
mod watch;

use std::path::{Path, PathBuf};

use gpui_kit::Context;
use sluice_core::{
    Content, EditWith, FileState, Launch, Opening, ServerId, TextFile, TextFormat, read_content,
};

pub use doc::Doc;
use item::Standing;
pub use item::{LocalEdit, Outside};

use super::edits::{EditorWish, Edits, MOST_AT_ONCE, Page, Record, TooLarge, Workspace};
use crate::strings;

/// A file of this PC is saved and now goes to a server.
pub struct SavedHere {
    /// The server it goes to.
    pub server: ServerId,
    /// The file on this PC.
    pub path: PathBuf,
}

impl Edits {
    /// The files of this PC that are edited.
    #[must_use]
    pub fn locals(&self) -> &[LocalEdit] {
        &self.local
    }

    /// One of them.
    #[must_use]
    pub fn local(&self, id: u64) -> Option<&LocalEdit> {
        self.local.iter().find(|edit| edit.id == id)
    }

    pub(super) fn local_mut(&mut self, id: u64) -> Option<&mut LocalEdit> {
        self.local.iter_mut().find(|edit| edit.id == id)
    }

    /// The names of the files with text that is not saved. What an earlier run left and
    /// nobody has taken up does not count.
    #[must_use]
    pub fn unsaved_local(&self) -> Vec<&str> {
        let taken_up = self.local.iter().filter(|edit| !edit.is_left());
        let unsaved = taken_up.filter(|edit| edit.has_draft());
        unsaved.map(LocalEdit::name).collect()
    }

    /// The edit of this file, while the editor has it.
    #[must_use]
    pub fn local_at(&self, path: &Path) -> Option<u64> {
        let holds = |edit: &&LocalEdit| edit.standing == Standing::Open && edit.path == path;
        self.local.iter().find(holds).map(|edit| edit.id)
    }

    /// Opens the chosen files of this PC, each with its size, where the settings say.
    pub fn open_local(&mut self, chosen: Vec<(PathBuf, u64)>, cx: &mut Context<Self>) {
        let left = chosen.len().saturating_sub(MOST_AT_ONCE);
        let built_in = self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn;
        for (path, size) in chosen.into_iter().take(MOST_AT_ONCE) {
            if built_in {
                self.open_here(path, size, cx);
            } else {
                self.launch_local(&path, cx);
            }
        }
        if left > 0 && built_in {
            cx.emit(EditorWish::LeftClosed(left));
        } else if left > 0 {
            self.tell(strings::opened_only(MOST_AT_ONCE, left), cx);
        }
    }

    fn open_here(&mut self, path: PathBuf, size: u64, cx: &mut Context<Self>) {
        let same = |edit: &&mut LocalEdit| edit.path == path;
        if let Some(edit) = self.local.iter_mut().find(same) {
            let (id, left) = (edit.id, edit.standing == Standing::Left);
            if !left {
                edit.standing = Standing::Open;
            }
            if left {
                self.resume_local(id, cx);
            } else if matches!(edit.page, Some(Page::Unloaded(_))) {
                self.read_local(id, cx);
            }
            return cx.emit(EditorWish::Show(id));
        }
        if Opening::of(size) == Opening::Refused {
            self.too_large.push(TooLarge::local(path, size));
            return cx.notify();
        }
        let workspace = match Workspace::create(self.services.store.folder()) {
            Ok(workspace) => workspace,
            Err(error) => {
                tracing::error!(%error, "no folder for unsaved text");
                let name = path.display().to_string();
                return self.tell(strings::not_opened(&name, strings::NO_COPY.get()), cx);
            }
        };
        self.next_id += 1;
        self.local
            .push(LocalEdit::new(self.next_id, path, workspace));
        self.read_local(self.next_id, cx);
        cx.emit(EditorWish::Show(self.next_id));
    }

    /// Reads the file, the first time or once more.
    pub(super) fn read_local(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        edit.page = Some(Page::Loading);
        let path = edit.path.clone();
        let read = cx.background_executor().spawn(async move {
            read_content(&path).map_err(|error| {
                tracing::warn!(%error, "a file cannot be read");
                error.kind()
            })
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            // The edits are gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.local_read(id, read, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn local_read(
        &mut self,
        id: u64,
        read: Result<(Content, FileState), std::io::ErrorKind>,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        match read {
            Ok((content, state)) => {
                edit.seen = Some(state);
                edit.page = Some(page_of(content));
            }
            Err(kind) => edit.page = Some(Page::Unloaded(strings::unread(kind).into())),
        }
        edit.save_record();
        self.watch_local(cx);
        cx.notify();
    }

    /// Takes up what an earlier run left: the file as it is now, with the unsaved text.
    pub(super) fn resume_local(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        edit.standing = Standing::Open;
        // Only for how to write it, should the file be gone.
        let format = match &edit.page {
            Some(Page::Text(file)) => Some(file.format),
            _ => None,
        };
        edit.page = Some(Page::Loading);
        let path = edit.path.clone();
        let read = cx.background_executor().spawn(async move {
            read_content(&path).map_err(|error| {
                tracing::warn!(%error, "a file with unsaved text cannot be read");
            })
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            // The edits are gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.resumed(id, format, read.ok(), cx))
                .ok();
        })
        .detach();
        cx.emit(EditorWish::Show(id));
        cx.notify();
    }

    fn resumed(
        &mut self,
        id: u64,
        format: Option<TextFormat>,
        read: Option<(Content, FileState)>,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        if let Some((content, state)) = read {
            let draft = edit.draft();
            let same =
                matches!(&content, Content::Text(file) if Some(&file.text) == draft.as_ref());
            // Written by another program since: that is asked about like any other change.
            if edit.seen != Some(state) && !same {
                edit.outside = Some(Outside::Changed(content.clone(), state));
            } else {
                edit.seen = Some(state);
            }
            edit.page = Some(page_of(content));
        } else {
            edit.seen = None;
            edit.outside = Some(Outside::Gone);
            let text = String::new();
            edit.page = format.map(|format| Page::Text(TextFile { text, format }.into()));
        }
        self.watch_local(cx);
        cx.notify();
    }

    /// Gives a file of this PC to the other program, which reads and writes it itself.
    pub fn launch_local(&mut self, path: &Path, cx: &mut Context<Self>) {
        let name = path.file_name().and_then(|name| name.to_str());
        let name = name.unwrap_or_default();
        let chosen = self.catalog.read(cx).settings().editor.clone();
        // A script must never run because somebody wanted to read it.
        let launch = Launch::of(name, chosen.as_deref());
        if let Err(error) = self.services.editor.open(path, &launch) {
            tracing::error!(%error, "the editor did not start");
            self.tell(strings::editor_failed(name), cx);
        }
    }

    /// Closes a file of this PC. Unsaved text stays and is offered at the next start.
    pub(super) fn close_local(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        if edit.writing {
            edit.standing = Standing::Ending;
        } else {
            self.drop_local(id);
        }
        cx.notify();
    }

    /// Takes the edit out, and its workspace with it unless unsaved text is in there.
    pub(super) fn drop_local(&mut self, id: u64) {
        let Some(index) = self.local.iter().position(|edit| edit.id == id) else {
            return;
        };
        let edit = self.local.remove(index);
        if !edit.has_draft() {
            edit.workspace.remove();
        }
    }

    /// Deletes what an earlier run left.
    pub(super) fn discard_local(&mut self, id: u64) {
        if let Some(index) = self.local.iter().position(|edit| edit.id == id) {
            self.local.remove(index).workspace.remove();
        }
    }

    /// A file or folder of this PC got another name in Sluice; what is open goes along.
    pub fn local_renamed(&mut self, from: &Path, to: &Path, cx: &mut Context<Self>) {
        for edit in &mut self.local {
            if let Ok(below) = edit.path.strip_prefix(from) {
                edit.path = if below.as_os_str().is_empty() {
                    to.to_path_buf()
                } else {
                    to.join(below)
                };
                edit.save_record();
                cx.notify();
            }
        }
    }

    /// An edit of an earlier run, as it was written down.
    pub(super) fn left_local(id: u64, workspace: Workspace, record: Record) -> Option<LocalEdit> {
        let mut edit = LocalEdit::new(id, record.local?, workspace);
        edit.standing = Standing::Left;
        edit.seen = record.uploaded;
        // Only for how to write it, should the file be gone by now.
        edit.page = record.format.map(|format| {
            Page::Text(
                TextFile {
                    text: String::new(),
                    format,
                }
                .into(),
            )
        });
        Some(edit)
    }
}

/// What the editor shows for what a file holds.
fn page_of(content: Content) -> Page {
    match content {
        Content::Text(file) => Page::Text(file.into()),
        Content::NotText => Page::NotText,
        Content::TooLarge => Page::Unloaded(strings::GROWN_TOO_LARGE.into()),
    }
}

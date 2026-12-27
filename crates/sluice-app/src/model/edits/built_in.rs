//! Edits in the editor inside Sluice: what it shows, saving, the draft of what is not
//! saved yet, and handing a file on to another program.

use std::{fs, path::Path, sync::Arc};

use gpui_kit::{Context, SharedString};
use sluice_core::{Encoding, RemotePath, SaveWatch, ServerId, TextFile};
use sluice_remote::RemoteFs;

use super::{Edit, EditState, EditorWish, Edits};
use crate::strings;

/// What the built-in editor has to show for an edit.
#[derive(Debug, Clone)]
pub enum Page {
    /// The file is on its way to this PC.
    Loading,
    /// It did not arrive; the text says why.
    Unloaded(SharedString),
    /// The account may not read it, and `sudo` could.
    Denied,
    /// A text editor would damage it.
    NotText,
    /// Its text, as it was opened.
    Text(Arc<TextFile>),
}

/// Why a save did not reach the copy, so that nothing was sent.
#[derive(Debug)]
pub enum NotSaved {
    /// The encoding of the file cannot hold these characters.
    Unmappable(Vec<char>),
    /// The copy on this PC could not be written.
    Copy,
}

/// A file that the built-in editor does not take because of its size.
pub struct TooLarge {
    /// The name of its server.
    pub server_name: String,
    /// The file on the server.
    pub remote: RemotePath,
    /// Its size in bytes.
    pub size: u64,
    /// The server it is on.
    pub server: ServerId,
    files: Arc<dyn RemoteFs>,
}

impl TooLarge {
    pub(super) fn new(
        (server, server_name): (ServerId, String),
        files: Arc<dyn RemoteFs>,
        remote: RemotePath,
        size: u64,
    ) -> Self {
        Self {
            server_name,
            remote,
            size,
            server,
            files,
        }
    }
}

impl Edits {
    /// The oldest of the edits the built-in editor has.
    #[must_use]
    pub fn in_editor(&self) -> Option<&Edit> {
        self.list.iter().find(|edit| edit.is_shown())
    }

    /// Asks the built-in editor to go to `line` of this file, counted from 1, once it shows
    /// it. A file that another program edits stays as it is.
    pub fn jump_to(&mut self, server: &ServerId, remote: &RemotePath, line: u64) {
        let same = |edit: &&mut Edit| edit.server == *server && edit.remote == *remote;
        if let Some(edit) = self.list.iter_mut().find(same) {
            edit.line = edit.built_in.then_some(line);
        }
    }

    /// The line the editor still has to go to, which it takes over with this.
    pub(crate) fn take_line(&mut self, id: u64) -> Option<u64> {
        self.item_mut(id)?.line.take()
    }

    /// The file that was just refused because of its size.
    #[must_use]
    pub fn too_large(&self) -> Option<&TooLarge> {
        self.too_large.first()
    }

    /// Writes `text` into the copy, in the encoding the file had, and sends it. While a save
    /// is on its way the new one follows it.
    pub fn save_text(
        &mut self,
        id: u64,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), NotSaved> {
        let Some(edit) = self.item_mut(id) else {
            return Ok(());
        };
        let Some(Page::Text(file)) = &edit.page else {
            return Ok(());
        };
        let bytes = file
            .format
            .encode(text)
            .map_err(|missing| NotSaved::Unmappable(missing.0))?;
        if let Err(error) = edit.workspace.write(&edit.copy, &bytes) {
            tracing::error!(%error, "a save was not written");
            return Err(NotSaved::Copy);
        }
        edit.workspace.drop_draft();
        self.upload(id, cx);
        Ok(())
    }

    /// Writes the file as UTF-8 from now on, for characters its encoding cannot hold.
    pub fn use_utf8(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(edit) = self.item_mut(id)
            && let Some(Page::Text(file)) = &mut edit.page
        {
            Arc::make_mut(file).format.encoding = Encoding::Utf8;
            cx.notify();
        }
    }

    /// Keeps what is typed but not saved, so that a crash does not lose it. It is never
    /// sent.
    pub fn keep_draft(&self, id: u64, text: &str) -> Result<(), NotSaved> {
        let Some(edit) = self.item(id) else {
            return Ok(());
        };
        edit.workspace.keep_draft(text).map_err(|error| {
            tracing::error!(%error, "a draft was not written");
            NotSaved::Copy
        })
    }

    /// Nothing typed is left that would be worth keeping.
    pub fn drop_draft(&self, id: u64) {
        if let Some(edit) = self.item(id) {
            edit.workspace.drop_draft();
        }
    }

    /// Continues what an earlier run left in this editor. A draft is only shown; what was
    /// saved but not sent goes to the server now.
    pub(super) fn take_up_in_editor(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        let (unsent, draft) = (edit.has_unsent(), edit.has_draft());
        // With both, the older save waits for a word, so that ending it asks.
        edit.state = if unsent && draft {
            EditState::Held
        } else {
            EditState::Open
        };
        self.show_copy(id, cx);
        cx.emit(EditorWish::Show(id));
        if unsent && !draft {
            self.upload(id, cx);
        }
    }

    /// Tries a download again that did not work.
    pub fn reload(&mut self, id: u64, cx: &mut Context<Self>) {
        self.fetch(id, cx);
    }

    /// Gives a file the editor cannot take to the other program.
    pub fn hand_over(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        edit.built_in = false;
        edit.page = None;
        edit.watch = edit.uploaded.map(SaveWatch::new);
        edit.save();
        self.launch(id, cx);
        self.watch(cx);
        cx.notify();
    }

    /// The user has read that the file is too large.
    pub fn dismiss_too_large(&mut self, cx: &mut Context<Self>) {
        self.take_too_large();
        cx.notify();
    }

    fn take_too_large(&mut self) -> Option<TooLarge> {
        (!self.too_large.is_empty()).then(|| self.too_large.remove(0))
    }

    /// Opens the refused file with the other program instead.
    pub fn open_too_large_outside(&mut self, cx: &mut Context<Self>) {
        if let Some(file) = self.take_too_large() {
            let owner = (file.server, file.server_name);
            self.start(owner, file.files, file.remote, false, cx);
        }
    }

    /// Puts the copy as it is now into the editor.
    pub(super) fn show_copy(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(edit) = self.item_mut(id) {
            edit.page = Some(read(&edit.file()));
            cx.notify();
        }
    }
}

fn read(copy: &Path) -> Page {
    match fs::read(copy) {
        Ok(bytes) => match TextFile::decode(&bytes) {
            Some(file) => Page::Text(Arc::new(file)),
            None => Page::NotText,
        },
        Err(error) => {
            tracing::warn!(%error, "a copy cannot be read");
            Page::Unloaded(strings::NO_COPY.into())
        }
    }
}

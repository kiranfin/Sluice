//! Edits in the editor inside Sluice: what it shows, saving, and handing a file on to
//! another program.

use std::{fs, path::Path, sync::Arc};

use gpui_kit::{Context, SharedString};
use sluice_core::{RemotePath, SaveWatch, ServerId, TextFile};
use sluice_remote::RemoteFs;

use super::{Edit, EditState, Edits};
use crate::strings;

/// What the built-in editor has to show for an edit.
#[derive(Debug, Clone)]
pub enum Page {
    /// The file is on its way to this PC.
    Loading,
    /// It did not arrive; the text says why.
    Unloaded(SharedString),
    /// A text editor would damage it.
    NotText,
    /// Its text, as it was opened.
    Text(Arc<TextFile>),
}

/// A file that the built-in editor does not take because of its size.
pub struct TooLarge {
    /// The name of its server.
    pub server_name: String,
    /// The file on the server.
    pub remote: RemotePath,
    /// Its size in bytes.
    pub size: u64,
    server: ServerId,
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
    /// The edit the built-in editor shows, the oldest first.
    #[must_use]
    pub fn in_editor(&self) -> Option<&Edit> {
        let shown = |edit: &&Edit| edit.page.is_some() && edit.is_open();
        self.list.iter().find(shown)
    }

    /// The file that was just refused because of its size.
    #[must_use]
    pub fn too_large(&self) -> Option<&TooLarge> {
        self.too_large.as_ref()
    }

    /// Whether the built-in editor or its refusal is on screen.
    #[must_use]
    pub fn has_editor(&self) -> bool {
        self.too_large.is_some() || self.in_editor().is_some()
    }

    /// Writes `text` into the copy, in the encoding the file had, and sends it. While a save
    /// is on its way nothing happens. The error is a sentence for the user.
    pub fn save_text(
        &mut self,
        id: u64,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        let Some(edit) = self.item_mut(id) else {
            return Ok(());
        };
        let Some(Page::Text(file)) = &edit.page else {
            return Ok(());
        };
        if matches!(edit.state, EditState::Uploading | EditState::Downloading) {
            return Ok(());
        }
        let bytes = file
            .format
            .encode(text)
            .map_err(|missing| strings::unmappable(&missing.0))?;
        if let Err(error) = edit.workspace.write(&edit.copy, &bytes) {
            tracing::error!(%error, "a save was not written");
            return Err(strings::COPY_NOT_WRITTEN.into());
        }
        self.upload(id, cx);
        Ok(())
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
        self.too_large = None;
        cx.notify();
    }

    /// Opens the refused file with the other program instead.
    pub fn open_too_large_outside(&mut self, cx: &mut Context<Self>) {
        if let Some(file) = self.too_large.take() {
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

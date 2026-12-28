//! One server file that is being edited.

use std::{io, path::PathBuf, sync::Arc};

use gpui_kit::SharedString;
use sluice_core::{FileState, RemotePath, SaveWatch, ServerId, Stamp, name_beside};
use sluice_remote::{Control, DirectWrite, RemoteFs, Replace, Unkept, Writing};

use super::{
    Page,
    workspace::{Record, Workspace},
};

/// Where an edit stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditState {
    /// The file is on its way to this PC.
    Downloading,
    /// The editor has it; saving uploads it.
    Open,
    /// A save is on its way to the server.
    Uploading,
    /// The server file is not what was last seen; holds what is there now.
    Conflict(Option<Stamp>),
    /// Only writing into the file itself would work, which needs the user's word.
    AwaitsDirect(DirectWrite),
    /// Only `sudo` could go on: with a save, or with a file that never arrived.
    AwaitsRoot,
    /// The user did not want to upload yet.
    Held,
    /// The last upload did not work; the text says why.
    Failed(SharedString),
    /// Left behind by an earlier run and offered to the user.
    Left,
    /// Taken up again, waiting for its server to be connected.
    Parked,
}

/// A server file with its copy on this PC.
pub struct Edit {
    /// Stays the same while other edits come and go.
    pub id: u64,
    /// The server the file is on.
    pub server: ServerId,
    /// Its name, for when it has been removed.
    pub server_name: String,
    /// The file on the server.
    pub remote: RemotePath,
    /// Where the edit stands.
    pub state: EditState,
    /// When a save last arrived on the server.
    pub uploaded_at: Option<i64>,
    /// Set if that save replaced a file without keeping a version of it.
    pub unkept: Option<Unkept>,
    pub(super) workspace: Workspace,
    /// Whether it belongs to the editor inside Sluice, which saves by itself.
    pub(super) built_in: bool,
    /// What that editor shows; `None` for other edits and while nothing is loaded.
    pub(super) page: Option<Page>,
    /// The line the editor goes to once it shows the text, counted from 1.
    pub(super) line: Option<u64>,
    /// Name of the copy, which stays when the remote name changes.
    pub(super) copy: String,
    pub(super) files: Option<Arc<dyn RemoteFs>>,
    pub(crate) control: Arc<Control>,
    pub(super) expected: Option<Stamp>,
    pub(super) uploaded: Option<FileState>,
    pub(super) watch: Option<SaveWatch>,
    /// How saves get into the file; anything but the plain way is the user's word.
    pub(super) writing: Writing,
    /// Number of the version beside the file that is being tried.
    pub(super) beside: Option<u32>,
    /// Ends as soon as the upload under way is through.
    pub(super) ending: bool,
}

impl Edit {
    pub(super) fn new(
        id: u64,
        workspace: Workspace,
        (server, server_name): (ServerId, String),
        remote: RemotePath,
    ) -> Self {
        Self {
            id,
            server,
            server_name,
            copy: remote.name().to_owned(),
            remote,
            state: EditState::Downloading,
            uploaded_at: None,
            unkept: None,
            workspace,
            built_in: false,
            page: None,
            line: None,
            files: None,
            control: Arc::default(),
            expected: None,
            uploaded: None,
            watch: None,
            writing: Writing::Beside,
            beside: None,
            ending: false,
        }
    }

    /// An edit as an earlier run wrote it down.
    pub(super) fn left(id: u64, workspace: Workspace, record: Record) -> Self {
        let remote = RemotePath::parse(&record.remote);
        let owner = (ServerId(record.server), record.server_name);
        let mut edit = Self::new(id, workspace, owner, remote);
        edit.state = EditState::Left;
        edit.copy = record.copy;
        edit.expected = record.expected;
        edit.uploaded = record.uploaded;
        edit.built_in = record.built_in;
        if record.root {
            edit.writing = Writing::Root;
        }
        edit
    }

    /// What the built-in editor shows for it.
    #[must_use]
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }

    /// Whether the built-in editor has it on screen, or could.
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.page.is_some() && self.is_open()
    }

    /// Whether text is kept that was typed into the built-in editor but not saved.
    #[must_use]
    pub fn has_draft(&self) -> bool {
        self.workspace.has_draft()
    }

    /// That text, to go on with it.
    #[must_use]
    pub fn draft(&self) -> Option<String> {
        self.workspace.draft().unwrap_or_else(|error| {
            tracing::error!(%error, "a draft cannot be read");
            None
        })
    }

    /// Where the newest text of this edit lies on this PC.
    #[must_use]
    pub fn kept_at(&self) -> PathBuf {
        if self.has_draft() {
            self.workspace.draft_path()
        } else {
            self.file()
        }
    }

    /// The file an upload reads. The built-in editor may write the copy at any time, so it
    /// sends it from a second one.
    pub(super) fn to_send(&self) -> io::Result<PathBuf> {
        if self.built_in {
            self.workspace.snapshot(&self.copy)
        } else {
            Ok(self.file())
        }
    }

    /// Whether it is read and written with `sudo`.
    #[must_use]
    pub fn uses_root(&self) -> bool {
        self.writing == Writing::Root
    }

    /// Whether there is a copy of the file, so that waiting is about sending it.
    #[must_use]
    pub fn has_arrived(&self) -> bool {
        self.uploaded.is_some()
    }

    /// The server file as it was last seen.
    #[must_use]
    pub fn stamp(&self) -> Option<Stamp> {
        self.expected
    }

    /// The name of the server file.
    #[must_use]
    pub fn name(&self) -> &str {
        self.remote.name()
    }

    /// The copy on this PC.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        self.workspace.path(&self.copy)
    }

    /// Whether the editor still counts as having it.
    #[must_use]
    pub fn is_open(&self) -> bool {
        !self.ending && self.state != EditState::Left
    }

    /// Whether the copy holds something that is not on the server.
    #[must_use]
    pub fn has_unsent(&self) -> bool {
        let now = FileState::read(&self.file());
        self.uploaded.is_some() && now.is_some() && now != self.uploaded
    }

    /// Where the next upload goes.
    pub(super) fn target(&self) -> RemotePath {
        let beside = self.beside.and_then(|number| {
            let name = name_beside(self.name(), number);
            self.remote.parent()?.join(&name)
        });
        beside.unwrap_or_else(|| self.remote.clone())
    }

    /// What the next upload may replace.
    pub(super) fn replace(&self) -> Replace {
        match (self.beside, self.expected) {
            (None, Some(expected)) => Replace::Only(expected),
            _ => Replace::Nothing,
        }
    }

    /// Writes down what a later run needs to know.
    pub(super) fn save(&self) {
        let record = Record {
            server: self.server.0.clone(),
            server_name: self.server_name.clone(),
            remote: self.remote.as_str().to_owned(),
            copy: self.copy.clone(),
            expected: self.expected,
            uploaded: self.uploaded,
            built_in: self.built_in,
            root: self.uses_root(),
            ..Record::default()
        };
        if let Err(error) = self.workspace.save(&record) {
            // Only the offer after a crash is lost.
            tracing::warn!(%error, "an edit was not written down");
        }
    }
}

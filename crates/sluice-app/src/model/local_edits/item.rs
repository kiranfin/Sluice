//! One file of this PC that is being edited.

use std::path::{Path, PathBuf};

use gpui_kit::SharedString;
use sluice_core::{Content, FileState, Probe, ServerId};

use super::super::edits::{Page, Record, Workspace};

/// What stands on disk instead of what the editor was given.
#[derive(Debug, Clone)]
pub enum Outside {
    /// Another program has written the file.
    Changed(Content, FileState),
    /// There is no file any more.
    Gone,
}

/// A save that has not reached the file yet.
pub(in crate::model) struct Pending {
    pub(super) text: String,
    pub(super) bytes: Vec<u8>,
    /// Goes into a new file beside, leaving what another program wrote.
    pub(super) beside: bool,
}

/// Where an edit stands between being offered, edited and gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::model) enum Standing {
    /// Left behind by an earlier run and offered to the user.
    Left,
    Open,
    /// Ends as soon as the save under way is through.
    Ending,
}

/// A file of this PC, which the editor writes itself. It has no copy and no connection.
pub struct LocalEdit {
    /// Unique among all edits, of this PC and of servers.
    pub id: u64,
    /// The file.
    pub path: PathBuf,
    /// Keeps only unsaved text.
    pub(in crate::model) workspace: Workspace,
    pub(in crate::model) page: Option<Page>,
    /// The file as it was last read or written.
    pub(in crate::model) seen: Option<FileState>,
    pub(in crate::model) outside: Option<Outside>,
    /// Why the last save did not reach the file.
    pub(in crate::model) failed: Option<SharedString>,
    /// What happened to the file last, for the footer.
    pub(in crate::model) said: Option<SharedString>,
    /// Counts the texts taken from the disk, so that the text area takes them over.
    pub(in crate::model) version: u32,
    /// Whether a save is being written right now.
    pub(in crate::model) writing: bool,
    pub(in crate::model) pending: Option<Pending>,
    /// The server the file goes to once it is written.
    pub(in crate::model) then_upload: Option<ServerId>,
    pub(in crate::model) standing: Standing,
    pub(in crate::model) line: Option<u64>,
    /// Whether a look at the disk is under way, so that no second one starts.
    pub(in crate::model) looking: bool,
    /// What the last look found; a change counts once two looks agree.
    pub(in crate::model) looked: Option<Probe>,
}

impl LocalEdit {
    pub(in crate::model) fn new(id: u64, path: PathBuf, workspace: Workspace) -> Self {
        Self {
            id,
            path,
            workspace,
            page: None,
            seen: None,
            outside: None,
            failed: None,
            said: None,
            version: 0,
            writing: false,
            pending: None,
            then_upload: None,
            standing: Standing::Open,
            line: None,
            looking: false,
            looked: None,
        }
    }

    /// The file name.
    #[must_use]
    pub fn name(&self) -> &str {
        let name = self.path.file_name().and_then(|name| name.to_str());
        name.unwrap_or_default()
    }

    /// The folder it lies in.
    #[must_use]
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }

    /// What the editor shows for it.
    #[must_use]
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }

    /// Whether the editor has it on screen, or could.
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.page.is_some() && self.standing == Standing::Open
    }

    /// Whether an earlier run left it and the user has not said what becomes of it.
    pub(in crate::model) fn is_left(&self) -> bool {
        self.standing == Standing::Left
    }

    /// Whether another program has changed or removed it.
    #[must_use]
    pub fn outside(&self) -> Option<&Outside> {
        self.outside.as_ref()
    }

    /// Why the last save did not reach the file.
    #[must_use]
    pub fn failed(&self) -> Option<&SharedString> {
        self.failed.as_ref()
    }

    /// What happened to the file last, such as a save.
    #[must_use]
    pub fn said(&self) -> Option<&SharedString> {
        self.said.as_ref()
    }

    /// Changes whenever another text was taken from the disk.
    #[must_use]
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Whether a save is on its way to the file.
    #[must_use]
    pub fn is_writing(&self) -> bool {
        self.writing
    }

    /// The text that is not saved, to go on with it.
    #[must_use]
    pub fn draft(&self) -> Option<String> {
        self.workspace.draft().unwrap_or_else(|error| {
            tracing::error!(%error, "a draft cannot be read");
            None
        })
    }

    /// Whether text is kept that was typed but not saved.
    #[must_use]
    pub fn has_draft(&self) -> bool {
        self.workspace.has_draft()
    }

    /// Writes down what a later run needs to offer unsaved text.
    pub(in crate::model) fn save_record(&self) {
        let format = match &self.page {
            Some(Page::Text(file)) => Some(file.format),
            _ => None,
        };
        let record = Record {
            local: Some(self.path.clone()),
            format,
            uploaded: self.seen,
            built_in: true,
            ..Record::default()
        };
        if let Err(error) = self.workspace.save(&record) {
            // Only the offer after a crash is lost.
            tracing::warn!(%error, "an edit was not written down");
        }
    }
}

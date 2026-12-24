//! What copying a selection of files and folders comes down to: the folders to create, the
//! files to copy, and what is left out.

mod compare;
mod download;
mod upload;

use std::path::PathBuf;

use sluice_core::RemotePath;

use crate::Job;

pub use compare::{Comparison, Scan, compare_tree};
pub use download::plan_download;
pub use upload::plan_upload;

/// A folder that has to exist before the files are copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Folder {
    /// On this PC.
    Local(PathBuf),
    /// On the server.
    Server(RemotePath),
}

/// One file of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    /// What to copy.
    pub job: Job,
    /// File name, for the user.
    pub name: String,
    /// Size of the source in bytes.
    pub size: u64,
    /// Set if the copy would replace a file that is newer than its source: the size of
    /// that file.
    pub replaces_newer: Option<u64>,
}

/// Why something was not planned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    /// The name could lead somewhere else than the chosen folder.
    UnsafeName,
    /// A link to a folder inside a copied folder, which could go round in circles.
    LinkedFolder,
    /// A file is where a folder has to go, or the other way round, or two names differ only
    /// in upper and lower case.
    Clash,
    /// It could not be read.
    Unreadable,
}

/// The result of planning.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Folders to create, every parent before its children.
    pub folders: Vec<Folder>,
    /// Files to copy.
    pub files: Vec<PlannedFile>,
    /// Names that are left out.
    pub skipped: Vec<(String, Skip)>,
    /// Files in picked folders that are not sent, because the server already has them.
    pub unchanged: usize,
}

impl Plan {
    /// Names of the files whose newer copy would be overwritten.
    pub fn newer_targets(&self) -> impl Iterator<Item = &str> {
        self.files
            .iter()
            .filter(|file| file.replaces_newer.is_some())
            .map(|file| file.name.as_str())
    }

    /// Sizes of those files.
    pub fn newer_sizes(&self) -> impl Iterator<Item = u64> {
        self.files.iter().filter_map(|file| file.replaces_newer)
    }

    fn skip(&mut self, name: &str, why: Skip) {
        self.skipped.push((name.to_owned(), why));
    }
}

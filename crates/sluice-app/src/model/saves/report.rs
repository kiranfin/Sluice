//! What there is to say about saved files.

use std::{collections::BTreeMap, path::PathBuf};

use sluice_core::{RemotePath, Stamp};

/// A saved file that stayed here, because the server may hold somebody else's work.
#[derive(Debug, Clone)]
pub struct Conflict {
    /// The saved file.
    pub local: PathBuf,
    /// How it was when it stayed here.
    pub here: Stamp,
    /// Its place on the server.
    pub remote: RemotePath,
    /// The server file as it was found; `None` if a folder is in the way.
    pub there: Option<Stamp>,
    /// The file is new here, and the server has the name already.
    pub taken: bool,
}

/// Changes that were too many, or not all seen, so that none of them went up.
#[derive(Debug, Clone)]
pub struct Flood {
    /// How many files changed, if that is known.
    pub count: Option<usize>,
    /// The pair to compare.
    pub local: PathBuf,
    /// Its folder on the server.
    pub remote: RemotePath,
}

/// Why nothing goes up any more until the next connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Off {
    /// A folder of a pair is not there.
    Missing(PathBuf),
    /// A folder of a pair cannot be read.
    Unreadable(PathBuf),
    /// Windows no longer reports what is saved.
    Unwatched,
}

impl Off {
    /// Why `folder` cannot be used.
    pub(super) fn folder(folder: PathBuf) -> Self {
        if folder.exists() {
            Self::Unreadable(folder)
        } else {
            Self::Missing(folder)
        }
    }
}

/// Saved files that could not be sent off.
#[derive(Debug, Clone)]
pub struct Trouble {
    /// Their names.
    pub names: Vec<String>,
    /// Why, for the user.
    pub reason: String,
    /// The connection was the trouble, so they are sent again.
    pub again: bool,
}

/// What came of the saves of one server.
#[derive(Debug, Default)]
pub struct Report {
    /// Files that stayed here, by their path.
    pub conflicts: BTreeMap<PathBuf, Conflict>,
    /// Set if a large change was left alone.
    pub flood: Option<Flood>,
    /// Set if the last saves could not be sent off.
    pub trouble: Option<Trouble>,
    /// Names that have just arrived.
    pub arrived: Vec<String>,
}

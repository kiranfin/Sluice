//! What the linked folders of this PC hold.

use std::{
    collections::HashMap,
    ffi::OsStr,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use sluice_core::{IgnoreRules, Links, RemotePath, ServerProfile, Stamp, save_target};
use sluice_remote::is_temporary;

use super::Off;

/// A file of this PC as it was read.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    pub(super) stamp: Stamp,
    /// The time as exact as the disk has it, unless only a transfer told of the file.
    exact: Option<SystemTime>,
}

impl Seen {
    fn of(metadata: &Metadata) -> Self {
        let exact = metadata.modified().ok();
        let since = exact.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        Self {
            stamp: Stamp {
                size: metadata.len(),
                modified: since.and_then(|since| i64::try_from(since.as_secs()).ok()),
            },
            exact,
        }
    }

    /// What a transfer left, known to the second only.
    pub(super) fn transferred(stamp: Stamp) -> Self {
        Self { stamp, exact: None }
    }

    /// Whether `now` is still this file. Two saves within one second differ.
    pub(super) fn is_still(&self, now: &Self) -> bool {
        self.stamp == now.stamp && self.exact.is_none_or(|exact| now.exact == Some(exact))
    }
}

/// A file that could go up, as it is now.
pub(super) struct Found {
    pub(super) local: PathBuf,
    /// Where it goes on the server.
    pub(super) target: RemotePath,
    pub(super) now: Seen,
}

/// What became of the paths that were touched.
#[derive(Default)]
pub(super) struct Looked {
    pub(super) files: Vec<Found>,
    pub(super) gone: Vec<PathBuf>,
}

/// The folders and names upload on save looks at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Rules {
    pub(super) links: Links,
    ignore: IgnoreRules,
}

impl Rules {
    pub(super) fn of(server: &ServerProfile) -> Self {
        Self {
            links: Links::of(server),
            ignore: server.ignore.clone(),
        }
    }

    /// Whether a file lies in a pair and no ignored name is on the way to it.
    pub(super) fn covers(&self, file: &Path) -> bool {
        save_target(&self.links, &self.ignore, file).is_some()
    }

    pub(super) fn folders(&self) -> Vec<PathBuf> {
        self.links.local_folders().map(Path::to_path_buf).collect()
    }

    /// A folder of a pair that is gone or cannot be read.
    pub(super) fn unreadable(&self) -> Option<Off> {
        let mut folders = self.links.local_folders();
        let broken = folders.find(|folder| fs::read_dir(folder).is_err());
        broken.map(|folder| Off::folder(folder.to_path_buf()))
    }

    /// Every file that could go up.
    pub(super) fn read_all(&self) -> HashMap<PathBuf, Seen> {
        let mut found = Looked::default();
        for folder in self.links.local_folders() {
            self.walk(folder, &mut found);
        }
        let files = found.files.into_iter();
        files.map(|file| (file.local, file.now)).collect()
    }

    /// The files behind what was touched. A folder that has appeared is read, because its
    /// files are not reported one by one.
    pub(super) fn look(&self, paths: HashMap<PathBuf, bool>) -> Looked {
        let mut looked = Looked::default();
        for (path, appeared) in paths {
            self.visit(path, appeared, &mut looked);
        }
        // A folder that was read may hold files that were touched as well.
        looked.files.sort_by(|a, b| a.local.cmp(&b.local));
        looked.files.dedup_by(|a, b| a.local == b.local);
        looked
    }

    fn walk(&self, folder: &Path, into: &mut Looked) {
        // What cannot be read inside a pair is left out, like in a comparison.
        let Ok(entries) = fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            self.visit(entry.path(), true, into);
        }
    }

    /// Links are left alone, and so are ignored names and Sluice's own temporary files.
    fn visit(&self, path: PathBuf, appeared: bool, into: &mut Looked) {
        let Some(target) = save_target(&self.links, &self.ignore, &path) else {
            return;
        };
        let name = path.file_name().and_then(OsStr::to_str);
        if name.is_some_and(is_temporary) {
            return;
        }
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            into.gone.push(path);
            return;
        };
        if metadata.is_dir() && appeared {
            self.walk(&path, into);
        } else if metadata.is_file() {
            let now = Seen::of(&metadata);
            into.files.push(Found {
                local: path,
                target,
                now,
            });
        }
    }
}

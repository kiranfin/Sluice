//! How a file of this PC differs from the one of the same name on the server.

use serde::{Deserialize, Serialize};

use crate::{Entry, EntryKind};

/// Times this close count as equal: FAT and some servers only keep even seconds.
const TOLERANCE_SECONDS: i64 = 2;

/// Size and time of a file, which is all the comparison looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Stamp {
    /// Size in bytes.
    pub size: u64,
    /// Last change in seconds since 1970, if known.
    pub modified: Option<i64>,
}

impl Stamp {
    /// The stamp of a listed entry.
    #[must_use]
    pub fn of(entry: &Entry) -> Self {
        Self {
            size: entry.size,
            modified: entry.modified,
        }
    }

    /// Whether this was changed later than `other`. Unknown times prove nothing.
    #[must_use]
    pub fn is_newer_than(self, other: Self) -> bool {
        match (self.modified, other.modified) {
            (Some(own), Some(theirs)) => own.saturating_sub(theirs) > TOLERANCE_SECONDS,
            _ => false,
        }
    }

    /// Same size and, as far as known, same time.
    #[must_use]
    pub fn same_as(self, other: Self) -> bool {
        self.size == other.size && !self.is_newer_than(other) && !other.is_newer_than(self)
    }
}

/// What is special about a file of this PC, seen from the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The server has nothing of this name.
    New,
    /// The copy on this PC differs and may be uploaded.
    Changed,
    /// The server's copy is newer. It is never part of "upload all".
    ServerNewer,
}

impl Mark {
    /// Whether "upload all" takes the entry.
    #[must_use]
    pub fn is_uploadable(self) -> bool {
        self != Self::ServerNewer
    }
}

/// Compares `local` with the server entry of the same name. Folders are only new or not;
/// what is inside is compared when they are opened.
#[must_use]
pub fn compare(local: &Entry, server: Option<&Entry>) -> Option<Mark> {
    let Some(server) = server else {
        return Some(Mark::New);
    };
    match (local.kind, server.kind) {
        (EntryKind::Folder, EntryKind::Folder) => None,
        (EntryKind::File, EntryKind::File) => {
            let (ours, theirs) = (Stamp::of(local), Stamp::of(server));
            if ours.same_as(theirs) {
                None
            } else if theirs.is_newer_than(ours) {
                Some(Mark::ServerNewer)
            } else {
                Some(Mark::Changed)
            }
        }
        // A file where the server has a folder, or the other way round.
        _ => Some(Mark::Changed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(size: u64, modified: i64) -> Entry {
        Entry::file("a.txt", size, Some(modified))
    }

    #[test]
    fn equal_size_and_nearly_equal_time_are_the_same() {
        assert_eq!(compare(&file(5, 100), Some(&file(5, 102))), None);
        assert_eq!(compare(&file(5, 102), Some(&file(5, 100))), None);
    }

    #[test]
    fn missing_on_the_server_is_new() {
        assert_eq!(compare(&file(5, 100), None), Some(Mark::New));
    }

    #[test]
    fn a_newer_server_file_is_never_uploaded_by_one_click() {
        let mark = compare(&file(5, 100), Some(&file(5, 103)));
        assert_eq!(mark, Some(Mark::ServerNewer));
        assert!(!Mark::ServerNewer.is_uploadable());
    }

    #[test]
    fn a_newer_or_differently_sized_local_file_is_changed() {
        let newer = compare(&file(5, 103), Some(&file(5, 100)));
        let resized = compare(&file(6, 100), Some(&file(5, 100)));
        assert_eq!((newer, resized), (Some(Mark::Changed), Some(Mark::Changed)));
    }

    #[test]
    fn folders_are_only_new_or_known() {
        let folder = Entry::folder("assets");
        assert_eq!(compare(&folder, Some(&folder)), None);
        assert_eq!(compare(&folder, None), Some(Mark::New));
        let clash = Entry::file("assets", 1, None);
        assert_eq!(compare(&clash, Some(&folder)), Some(Mark::Changed));
    }
}

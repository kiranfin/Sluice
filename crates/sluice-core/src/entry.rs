//! One entry of a folder, local or remote, and the order lists show them in.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

/// What an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A directory, or a link that leads to one.
    Folder,
    /// Anything else.
    File,
}

/// One line of a folder listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Name without the folder.
    pub name: String,
    /// Folder or file.
    pub kind: EntryKind,
    /// Size in bytes; meaningless for folders.
    pub size: u64,
    /// Last change in seconds since 1970, if the source knows it.
    pub modified: Option<i64>,
    /// Only shown on request.
    pub hidden: bool,
    /// A symbolic link or junction. Its kind and size are those of what it points to, but
    /// deleting it must not touch that.
    pub link: bool,
    /// Unix rights of a server entry, those of the target for a link. `None` on this PC and
    /// where the server does not tell.
    pub permissions: Option<u32>,
}

impl Entry {
    /// A plain file, as most entries are.
    #[must_use]
    pub fn file(name: &str, size: u64, modified: Option<i64>) -> Self {
        Self {
            name: name.to_owned(),
            kind: EntryKind::File,
            size,
            modified,
            hidden: name.starts_with('.'),
            link: false,
            permissions: None,
        }
    }

    /// A plain folder.
    #[must_use]
    pub fn folder(name: &str) -> Self {
        Self {
            kind: EntryKind::Folder,
            ..Self::file(name, 0, None)
        }
    }
}

/// The column a list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortKey {
    /// File name, ignoring case.
    #[default]
    Name,
    /// Time of the last change.
    Modified,
    /// Size in bytes.
    Size,
    /// How a file differs from the server. An entry does not know that, so [`visible`] keeps
    /// the order by name and whoever compares sorts by it.
    Status,
}

/// How a list is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SortOrder {
    /// Column.
    pub key: SortKey,
    /// Largest or latest first.
    pub descending: bool,
}

impl SortOrder {
    /// The order after a click on the heading of `key`. Sizes and dates start with the
    /// largest and latest, and the status with what differs, because that is what one looks
    /// for.
    #[must_use]
    pub fn clicked(self, key: SortKey) -> Self {
        let descending = if self.key == key {
            !self.descending
        } else {
            matches!(key, SortKey::Modified | SortKey::Size)
        };
        Self { key, descending }
    }

    fn compare(self, a: &Entry, b: &Entry) -> Ordering {
        // Letter by letter, so that sorting a long list makes no copies of the names. Names
        // that only differ in case keep one order, however the server listed them.
        let by_name = || {
            lowercase(&a.name)
                .cmp(lowercase(&b.name))
                .then(a.name.cmp(&b.name))
        };
        let chosen = match self.key {
            SortKey::Name => by_name(),
            SortKey::Modified => a.modified.cmp(&b.modified),
            SortKey::Size => a.size.cmp(&b.size),
            SortKey::Status => Ordering::Equal,
        };
        let chosen = if self.descending {
            chosen.reverse()
        } else {
            chosen
        };
        chosen.then_with(by_name)
    }
}

fn lowercase(name: &str) -> impl Iterator<Item = char> {
    name.chars().flat_map(char::to_lowercase)
}

/// The entries a list shows: hidden ones only on request, folders always first.
#[must_use]
pub fn visible(entries: &[Entry], show_hidden: bool, order: SortOrder) -> Vec<Entry> {
    let mut shown: Vec<Entry> = entries
        .iter()
        .filter(|entry| show_hidden || !entry.hidden)
        .cloned()
        .collect();
    shown.sort_by(|a, b| {
        let folders_first = (a.kind == EntryKind::File).cmp(&(b.kind == EntryKind::File));
        folders_first.then_with(|| order.compare(a, b))
    });
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, kind: EntryKind, size: u64, modified: i64) -> Entry {
        Entry {
            kind,
            ..Entry::file(name, size, Some(modified))
        }
    }

    fn sample() -> Vec<Entry> {
        vec![
            entry("zebra.txt", EntryKind::File, 1, 30),
            entry("Apple.txt", EntryKind::File, 3, 10),
            entry(".env", EntryKind::File, 2, 20),
            entry("logs", EntryKind::Folder, 0, 5),
        ]
    }

    fn names(shown: &[Entry]) -> Vec<&str> {
        shown.iter().map(|entry| entry.name.as_str()).collect()
    }

    #[test]
    fn folders_come_first_and_names_ignore_case() {
        let shown = visible(&sample(), false, SortOrder::default());
        assert_eq!(names(&shown), ["logs", "Apple.txt", "zebra.txt"]);
    }

    #[test]
    fn hidden_entries_appear_on_request() {
        let shown = visible(&sample(), true, SortOrder::default());
        assert_eq!(names(&shown), ["logs", ".env", "Apple.txt", "zebra.txt"]);
    }

    #[test]
    fn a_new_column_starts_with_the_largest_and_a_second_click_turns_it() {
        let by_size = SortOrder::default().clicked(SortKey::Size);
        let shown = visible(&sample(), false, by_size);
        assert_eq!(names(&shown), ["logs", "Apple.txt", "zebra.txt"]);

        let turned = by_size.clicked(SortKey::Size);
        let shown = visible(&sample(), false, turned);
        assert_eq!(names(&shown), ["logs", "zebra.txt", "Apple.txt"]);
    }

    #[test]
    fn dates_sort_latest_first() {
        let by_date = SortOrder::default().clicked(SortKey::Modified);
        let shown = visible(&sample(), false, by_date);
        assert_eq!(names(&shown), ["logs", "zebra.txt", "Apple.txt"]);
    }

    #[test]
    fn names_that_only_differ_in_case_keep_one_order() {
        let file = |name: &str| entry(name, EntryKind::File, 1, 1);
        let one = [file("readme"), file("README")];
        let other = [file("README"), file("readme")];
        for listed in [one, other] {
            let shown = visible(&listed, false, SortOrder::default());
            assert_eq!(names(&shown), ["README", "readme"]);
        }
    }
}

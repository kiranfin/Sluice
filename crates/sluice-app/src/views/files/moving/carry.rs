//! The move itself: one entry after the other, and what became of each.

use std::{fs, sync::Arc};

use gpui_kit::SharedString;
use sluice_core::{Entry, EntryKind};
use sluice_remote::{RemoteError, RemoteFs};

use super::super::{change::local_refused, dialogs::NAMED};
use crate::{model::Place, strings};

/// Entries on their way from one folder into another of the same side.
#[derive(Debug, Clone)]
pub(in crate::views::files) struct Move {
    pub(in crate::views::files) from: Place,
    pub(in crate::views::files) into: Place,
    pub(in crate::views::files) entries: Vec<Entry>,
}

impl Move {
    /// The way back for the entries that have arrived.
    pub(super) fn back(&self, entries: Vec<Entry>) -> Self {
        Self {
            from: self.into.clone(),
            into: self.from.clone(),
            entries,
        }
    }
}

/// Whether one of the folders among `entries` of `from` is `into` or holds it.
pub(in crate::views::files) fn into_itself(from: &Place, entries: &[Entry], into: &Place) -> bool {
    entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Folder)
        .filter_map(|entry| from.child(&entry.name))
        .any(|folder| into.lies_in(&folder))
}

/// Who does the renaming.
pub(super) enum Mover {
    Local,
    Remote(Arc<dyn RemoteFs>),
}

/// Why an entry did not move.
enum Refused {
    /// The folder has an entry of that name.
    Taken,
    Failed(SharedString),
    /// The server did not answer.
    Offline(SharedString),
}

/// What became of the entries of a move.
#[derive(Debug, Default)]
pub(super) struct Report {
    pub(super) moved: Vec<Entry>,
    /// Stayed, as the folder has their names.
    taken: Vec<String>,
    /// The entry that stopped the move, and why.
    failed: Option<(String, SharedString)>,
    /// The connection broke, so what moved cannot be taken back.
    pub(super) offline: bool,
    /// Never tried, after the one that failed.
    left: Vec<String>,
}

impl Report {
    /// What the user has to be told, unless all of it moved.
    pub(super) fn trouble(&self, folder: &str) -> Option<String> {
        let mut sentences = Vec::new();
        if let Some((name, reason)) = &self.failed {
            sentences.push(strings::move_failed(name, reason));
            if !self.moved.is_empty() {
                let moved: Vec<String> = self.moved.iter().map(|one| one.name.clone()).collect();
                sentences.push(strings::moved_so_far(&listed(&moved)));
            }
            if !self.left.is_empty() {
                sentences.push(strings::not_moved(&listed(&self.left)));
            }
        }
        if !self.taken.is_empty() {
            sentences.push(strings::names_taken(folder, &listed(&self.taken)));
        }
        (!sentences.is_empty()).then(|| sentences.join(" "))
    }
}

/// The first names in a line, and how many more there are.
fn listed(names: &[String]) -> String {
    let more = names.len().saturating_sub(NAMED);
    let first = names.iter().take(NAMED).cloned();
    let rest = (more > 0).then(|| strings::and_more(more));
    first.chain(rest).collect::<Vec<_>>().join(", ")
}

impl Mover {
    /// Gives `from` the path `to`, unless something is there.
    async fn rename(&self, from: &Place, to: &Place) -> Result<(), Refused> {
        match (self, from, to) {
            (Self::Local, Place::Local(from), Place::Local(to)) => {
                // Windows would replace a file without a word.
                if to.symlink_metadata().is_ok() {
                    return Err(Refused::Taken);
                }
                fs::rename(from, to).map_err(|error| Refused::Failed(local_refused(&error).into()))
            }
            (Self::Remote(files), Place::Remote(from), Place::Remote(to)) => files
                .rename(from.clone(), to.clone())
                .await
                .map_err(|error| match error {
                    RemoteError::AlreadyExists => Refused::Taken,
                    other => {
                        tracing::warn!(error = %other, "moving failed");
                        let reason = strings::remote_error(&other);
                        if other.is_offline() {
                            Refused::Offline(reason)
                        } else {
                            Refused::Failed(reason)
                        }
                    }
                }),
            _ => Err(Refused::Failed(strings::FOLDER_FAILED.into())),
        }
    }
}

/// Moves what can be moved. A taken name is passed over, any other failure ends it, as the
/// next one would hardly fare better.
pub(super) async fn carry_out(mover: Mover, wanted: Move) -> Report {
    let mut report = Report::default();
    let mut entries = wanted.entries.into_iter();
    for entry in entries.by_ref() {
        let (from, to) = (
            wanted.from.child(&entry.name),
            wanted.into.child(&entry.name),
        );
        // A name a server made up, which leads elsewhere.
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        match mover.rename(&from, &to).await {
            Ok(()) => report.moved.push(entry),
            Err(Refused::Taken) => report.taken.push(entry.name),
            Err(Refused::Failed(reason)) => {
                report.failed = Some((entry.name, reason));
                break;
            }
            Err(Refused::Offline(reason)) => {
                report.failed = Some((entry.name, reason));
                report.offline = true;
                break;
            }
        }
    }
    report.left = entries.map(|entry| entry.name).collect();
    report
}

#[cfg(test)]
mod tests {
    use sluice_core::RemotePath;

    use super::*;

    fn remote(path: &str) -> Place {
        Place::Remote(RemotePath::parse(path))
    }

    #[test]
    fn a_folder_never_goes_into_itself() {
        let chosen = [Entry::folder("img"), Entry::file("a.txt", 1, None)];
        let goes = |into: &str| !into_itself(&remote("/srv"), &chosen, &remote(into));

        assert!(!goes("/srv/img"));
        assert!(!goes("/srv/img/icons"));
        assert!(goes("/srv/img-old"));
        assert!(goes("/"));
        assert!(goes("/srv/a.txt"), "only a folder can hold the target");
    }

    #[test]
    fn a_move_that_stops_halfway_says_what_happened_to_each() {
        let report = Report {
            moved: vec![Entry::file("a", 1, None)],
            taken: vec!["b".to_owned()],
            failed: Some(("c".to_owned(), "Nope.".into())),
            left: vec!["d".to_owned(), "e".to_owned()],
            offline: false,
        };

        let said = report.trouble("img").unwrap_or_default();

        for part in ["c ", "Nope.", ": a.", ": d, e.", "img", ": b."] {
            assert!(said.contains(part), "{part} is missing in {said}");
        }
        assert_eq!(Report::default().trouble("img"), None);
    }
}

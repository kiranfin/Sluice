//! Which entries a column lists and in which order.

use std::{collections::HashMap, rc::Rc};

use gpui_kit::{App, Context};
use sluice_core::{Entry, EntryKind, Mark, SortKey, SortOrder, visible};

use super::Column;

/// What of a list differs from the other side, counted once when it changes and not on
/// every frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Differing {
    /// How many entries "upload all" would send.
    pub uploadable: usize,
    /// Whether one of those is a folder.
    pub folders: bool,
    /// Whether there are folders on both sides, which are not looked into.
    pub unchecked_folders: bool,
}

/// Where an entry stands when sorting by status: what differs comes first, in the order of
/// the words.
fn rank(mark: Option<Mark>) -> u8 {
    match mark {
        Some(Mark::Changed) => 0,
        Some(Mark::New) => 1,
        Some(Mark::ServerNewer) => 2,
        None => 3,
    }
}

/// Sorts entries that are already in the order of their names by how they differ.
fn sort_by_mark(shown: &mut [Entry], marks: &HashMap<String, Mark>, descending: bool) {
    shown.sort_by_key(|entry| {
        let rank = rank(marks.get(&entry.name).copied());
        let rank = if descending { u8::MAX - rank } else { rank };
        (entry.kind == EntryKind::File, rank)
    });
}

impl Column {
    /// The sort order this column uses.
    #[must_use]
    pub fn sort(&self, cx: &App) -> SortOrder {
        let settings = self.catalog.read(cx).settings();
        if self.is_remote() {
            settings.remote_sort
        } else {
            settings.local_sort
        }
    }

    /// Sorts by `key`, or turns the order around.
    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        let order = self.sort(cx).clicked(key);
        let remote = self.is_remote();
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(
                |settings| {
                    if remote {
                        settings.remote_sort = order;
                    } else {
                        settings.local_sort = order;
                    }
                },
                cx,
            );
        });
    }

    /// Shows the result of a comparison.
    pub fn set_marks(&mut self, marks: HashMap<String, Mark>, cx: &mut Context<Self>) {
        if *self.marks == marks {
            return;
        }
        self.marks = Rc::new(marks);
        if self.arranged.1.key == SortKey::Status {
            self.arrange(cx);
        } else {
            self.count_differing();
            cx.notify();
        }
    }

    /// Most settings do not concern a list, and sorting a long one is not free.
    pub(super) fn follow_settings(&mut self, cx: &mut Context<Self>) {
        let wanted = (self.catalog.read(cx).settings().show_hidden, self.sort(cx));
        if wanted != self.arranged {
            self.arrange(cx);
        }
    }

    pub(super) fn arrange(&mut self, cx: &mut Context<Self>) {
        let show_hidden = self.catalog.read(cx).settings().show_hidden;
        let order = self.sort(cx);
        self.arranged = (show_hidden, order);
        let mut shown = visible(&self.entries, show_hidden, order);
        if order.key == SortKey::Status {
            sort_by_mark(&mut shown, &self.marks, order.descending);
        }
        self.listed = Rc::new(shown);
        self.revision += 1;
        self.count_differing();
        self.narrow(cx);
    }

    fn count_differing(&mut self) {
        let mut differing = Differing::default();
        for entry in self.listed.iter() {
            let folder = entry.kind == EntryKind::Folder;
            let mark = self.marks.get(&entry.name).copied();
            if mark.is_some_and(Mark::is_uploadable) {
                differing.uploadable += 1;
                differing.folders |= folder;
            }
            differing.unchecked_folders |= folder && mark.is_none();
        }
        self.differing = differing;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(shown: &[Entry]) -> Vec<&str> {
        shown.iter().map(|entry| entry.name.as_str()).collect()
    }

    #[test]
    fn what_differs_comes_first_and_folders_stay_on_top() {
        let entries = || {
            vec![
                Entry::folder("assets"),
                Entry::folder("css"),
                Entry::file("a.txt", 1, None),
                Entry::file("b.txt", 1, None),
                Entry::file("c.txt", 1, None),
            ]
        };
        let marks = HashMap::from([
            ("css".to_owned(), Mark::New),
            ("b.txt".to_owned(), Mark::New),
            ("c.txt".to_owned(), Mark::Changed),
        ]);

        let mut shown = entries();
        sort_by_mark(&mut shown, &marks, false);
        assert_eq!(names(&shown), ["css", "assets", "c.txt", "b.txt", "a.txt"]);

        let mut shown = entries();
        sort_by_mark(&mut shown, &marks, true);
        assert_eq!(names(&shown), ["assets", "css", "a.txt", "b.txt", "c.txt"]);
    }
}

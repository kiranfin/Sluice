//! What a comparison found and what the user has picked of it. Picking rules what is
//! uploaded and what is deleted, so the two can never mix.

mod under_way;

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use sluice_core::{Difference, EntryKind, RemotePath, State};
use sluice_remote::{Folder, Job, Plan, PlannedFile, Replace, Writing};

/// The differences of two folders, with ticks and a filter.
pub struct Review {
    local: PathBuf,
    remote: RemotePath,
    differences: Vec<Difference>,
    /// Places of the lines the filter lets through, so that a long list is found fast.
    shown: Vec<usize>,
    /// Paths of the ticked lines.
    ticked: HashSet<String>,
    /// Paths of the lines an upload is working on.
    under_way: HashSet<String>,
    filter: Option<State>,
}

impl Review {
    /// What was found below `local` and `remote`, with the ticks of the start.
    #[must_use]
    pub fn new(local: PathBuf, remote: RemotePath, differences: Vec<Difference>) -> Self {
        let ticked = differences
            .iter()
            .filter(|one| one.state.is_ticked_at_first())
            .map(|one| one.path.clone())
            .collect();
        let mut review = Self {
            local,
            remote,
            differences,
            shown: Vec::new(),
            ticked,
            under_way: HashSet::new(),
            filter: None,
        };
        review.set_filter(None);
        review
    }

    /// Whether nothing differs.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.differences.is_empty()
    }

    /// The state the list is narrowed to.
    #[must_use]
    pub fn filter(&self) -> Option<State> {
        self.filter
    }

    /// Narrows the list to one state, or shows all. Ticks stay as they are.
    pub fn set_filter(&mut self, filter: Option<State>) {
        self.filter = filter;
        let fits = |one: &Difference| filter.is_none_or(|state| one.state == state);
        self.shown = (0..self.differences.len())
            .filter(|&index| fits(&self.differences[index]))
            .collect();
    }

    /// How many lines have this state, or how many there are.
    #[must_use]
    pub fn count(&self, state: Option<State>) -> usize {
        let fits = |one: &&Difference| state.is_none_or(|state| one.state == state);
        self.differences.iter().filter(fits).count()
    }

    /// The lines the filter lets through.
    pub fn shown(&self) -> impl Iterator<Item = &Difference> {
        self.shown.iter().map(|&index| &self.differences[index])
    }

    /// How many lines the filter lets through.
    #[must_use]
    pub fn len(&self) -> usize {
        self.shown.len()
    }

    /// The line at this place of the shown ones.
    #[must_use]
    pub fn line(&self, index: usize) -> Option<&Difference> {
        self.shown.get(index).map(|&index| &self.differences[index])
    }

    /// Whether the line of this path is ticked.
    #[must_use]
    pub fn is_ticked(&self, path: &str) -> bool {
        self.ticked.contains(path)
    }

    /// Ticks a line or takes its tick away. A line under way stays as it is.
    pub fn toggle(&mut self, path: &str) {
        if !self.under_way.contains(path) && !self.ticked.remove(path) {
            self.ticked.insert(path.to_owned());
        }
    }

    /// The ticks as they are now, to build on or to come back to.
    #[must_use]
    pub fn ticks(&self) -> HashSet<String> {
        self.ticked.clone()
    }

    /// The ticks as a pull over their column leaves them: the shown line it was pressed on
    /// changes, and every line up to the one it reaches follows it. The others, and all of
    /// them without a line `reached`, are as `before`.
    pub fn sweep_ticks(&mut self, before: &HashSet<String>, reached: Option<(usize, usize)>) {
        let first = reached.and_then(|(from, _)| self.line(from));
        let tick = first.is_some_and(|line| !before.contains(&line.path));
        let reached = reached.filter(|_| first.is_some());
        let lines = self.shown.iter().enumerate();
        for (index, &line) in lines {
            let path = &self.differences[line].path;
            let touched =
                reached.is_some_and(|(from, to)| (from.min(to)..=from.max(to)).contains(&index));
            let ticked = if touched { tick } else { before.contains(path) };
            if self.under_way.contains(path) {
                continue;
            }
            if ticked {
                self.ticked.insert(path.clone());
            } else {
                self.ticked.remove(path);
            }
        }
    }

    /// The shown lines the tick for all covers: what is new or changed and not under way.
    /// Gives how many of them are ticked and how many there are.
    #[must_use]
    pub fn covered(&self) -> (usize, usize) {
        self.coverable().fold((0, 0), |(ticked, all), one| {
            (ticked + usize::from(self.is_ticked(&one.path)), all + 1)
        })
    }

    fn coverable(&self) -> impl Iterator<Item = &Difference> {
        self.shown()
            .filter(|one| one.state.is_ticked_at_first() && !self.is_under_way(&one.path))
    }

    /// Ticks every covered line, or clears them if all are ticked.
    pub fn toggle_covered(&mut self) {
        let (ticked, all) = self.covered();
        let paths: Vec<String> = self.coverable().map(|one| one.path.clone()).collect();
        for path in paths {
            if ticked == all {
                self.ticked.remove(&path);
            } else {
                self.ticked.insert(path);
            }
        }
    }

    /// How many lines are ticked, and how many of those the filter hides.
    #[must_use]
    pub fn ticked(&self) -> (usize, usize) {
        let visible = self.shown().filter(|one| self.is_ticked(&one.path)).count();
        (self.ticked.len(), self.ticked.len() - visible)
    }

    /// The ticked lines of this PC, which an upload sends.
    pub fn uploads(&self) -> impl Iterator<Item = &Difference> {
        self.chosen().filter(|one| one.local.is_some())
    }

    /// The ticked lines only the server has, which deleting removes.
    pub fn deletions(&self) -> impl Iterator<Item = &Difference> {
        self.chosen().filter(|one| one.local.is_none())
    }

    fn chosen(&self) -> impl Iterator<Item = &Difference> {
        self.differences
            .iter()
            .filter(|one| self.is_ticked(&one.path))
    }

    /// Where a line is on the server.
    #[must_use]
    pub fn server_path(&self, path: &str) -> Option<RemotePath> {
        path.split('/')
            .try_fold(self.remote.clone(), |folder, name| folder.join(name))
    }

    /// Whether there are two files whose lines can be compared. Not while an upload is
    /// working on one of them.
    #[must_use]
    pub fn can_differ(&self, line: &Difference) -> bool {
        let both = line.local.is_some() && line.server.is_some();
        both && line.kind == EntryKind::File && !self.is_under_way(&line.path)
    }

    /// Where a line is on this PC.
    #[must_use]
    pub fn local_path(&self, path: &str) -> PathBuf {
        path.split('/')
            .fold(Path::to_path_buf(&self.local), |folder, name| {
                folder.join(name)
            })
    }

    /// Takes out lines, such as deleted ones. A filter that would show nothing goes.
    pub fn remove(&mut self, paths: &HashSet<String>) {
        self.differences.retain(|one| !paths.contains(&one.path));
        self.ticked.retain(|path| !paths.contains(path));
        self.set_filter(self.filter);
        if self.shown.is_empty() {
            self.set_filter(None);
        }
    }

    /// The upload of the ticked lines. Each file only replaces what was compared, so that
    /// one that has changed on the server since is left alone.
    #[must_use]
    pub fn plan(&self) -> Plan {
        let mut plan = Plan::default();
        let mut folders = HashSet::new();
        let mut make = |plan: &mut Plan, folder: RemotePath| {
            if folders.insert(folder.as_str().to_owned()) {
                plan.folders.push(Folder::Server(folder));
            }
        };
        for one in self.uploads() {
            let (Some(to), Some(local)) = (self.server_path(&one.path), one.local) else {
                continue;
            };
            if one.kind == EntryKind::Folder {
                make(&mut plan, to);
                continue;
            }
            if let Some(folder) = to.parent().filter(|_| one.state == State::New) {
                make(&mut plan, folder);
            }
            let name = to.name().to_owned();
            plan.files.push(PlannedFile {
                job: Job::Upload {
                    from: self.local_path(&one.path),
                    to,
                    writing: Writing::Beside,
                    replace: one.server.map_or(Replace::Nothing, Replace::Only),
                    keep: None,
                },
                name,
                size: local.size,
                replaces_newer: one
                    .server
                    .filter(|_| one.state == State::ServerNewer)
                    .map(|server| server.size),
            });
        }
        plan
    }
}

#[cfg(test)]
mod tests;

//! Lines an upload is working on right now. What they will be is not decided yet, so they
//! cannot be ticked.

use std::collections::HashSet;

use sluice_core::{Difference, EntryKind, RemotePath, State};
use sluice_remote::is_temporary;

use super::Review;

/// The targets of the running uploads, as the lines name them.
#[derive(Default)]
struct Targets {
    files: HashSet<String>,
    /// Every folder with an upload somewhere inside.
    above: HashSet<String>,
    /// Folders an upload writes into itself, where its temporary files are.
    beside: HashSet<String>,
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

impl Targets {
    fn new(remote: &RemotePath, targets: &[RemotePath]) -> Self {
        let mut this = Self::default();
        let root = remote.parts();
        for target in targets {
            let parts = target.parts();
            let Some(below) = parts.strip_prefix(root.as_slice()) else {
                continue;
            };
            let path = below.join("/");
            this.beside.insert(parent(&path).to_owned());
            let mut folder = parent(&path);
            while !folder.is_empty() {
                this.above.insert(folder.to_owned());
                folder = parent(folder);
            }
            this.files.insert(path);
        }
        this
    }

    fn is_file(&self, line: &Difference) -> bool {
        line.kind == EntryKind::File && self.files.contains(&line.path)
    }

    /// Whether an upload is working on the line.
    fn concern(&self, line: &Difference) -> bool {
        // Deleting a folder would take the upload inside with it.
        let holds = line.kind == EntryKind::Folder && self.above.contains(&line.path);
        holds || self.files.contains(&line.path)
    }

    /// Whether the line is the temporary file of one of the uploads.
    fn made(&self, line: &Difference) -> bool {
        let name = line.path.rsplit('/').next().unwrap_or_default();
        line.state == State::ServerOnly
            && is_temporary(name)
            && self.beside.contains(parent(&line.path))
    }
}

impl Review {
    /// Marks the lines that the uploads to `targets` are about and takes their ticks away.
    /// Their temporary files are nothing to deal with, so those lines go.
    pub fn mark_under_way(&mut self, targets: &[RemotePath]) {
        let targets = Targets::new(&self.remote, targets);
        self.take_out(|line| targets.made(line));
        self.under_way = self.paths_where(|line| targets.concern(line));
        self.ticked.retain(|path| !self.under_way.contains(path));
    }

    /// Takes out what the uploads to `targets` have settled: the files are on the server
    /// now, and their temporary files are gone.
    pub fn arrived(&mut self, targets: &[RemotePath]) {
        let targets = Targets::new(&self.remote, targets);
        self.take_out(|line| targets.is_file(line) || targets.made(line));
    }

    fn paths_where(&self, fits: impl Fn(&Difference) -> bool) -> HashSet<String> {
        let found = self.differences.iter().filter(|line| fits(line));
        found.map(|line| line.path.clone()).collect()
    }

    fn take_out(&mut self, fits: impl Fn(&Difference) -> bool) {
        let paths = self.paths_where(fits);
        if !paths.is_empty() {
            self.remove(&paths);
        }
    }

    /// Whether an upload is working on the line of this path.
    #[must_use]
    pub fn is_under_way(&self, path: &str) -> bool {
        self.under_way.contains(path)
    }
}

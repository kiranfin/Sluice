//! What is kept about one watched server, and what changes it.

use std::{
    any::Any,
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

use gpui_kit::Task;
use sluice_core::Stamp;
use sluice_remote::{Job, PlannedFile, RemoteFs, Replace, Writing};

use super::{
    disk::{Found, Rules, Seen},
    report::{Flood, Off, Report},
};
use crate::services::Noticed;

/// What is kept about one watched server.
pub(super) struct Watched {
    pub(super) files: Arc<dyn RemoteFs>,
    pub(super) rules: Rules,
    pub(super) paused: bool,
    pub(super) off: Option<Off>,
    /// The files of this PC as they were when the server last had them or was older than
    /// them; `None` while they are read for the first time.
    pub(super) known: Option<HashMap<PathBuf, Seen>>,
    pub(super) pending: Noticed,
    /// Saved while the queue was still writing their target.
    pub(super) held: HashSet<PathBuf>,
    /// Saved, but the server could not be reached for them.
    pub(super) unsent: HashSet<PathBuf>,
    /// The server is being connected to anew; what is saved meanwhile waits for that.
    pub(super) parked: bool,
    /// What was read of each file that is in the queue, by where it goes.
    pub(super) queued: HashMap<String, Seen>,
    /// Targets the user allows to be written into, until the connection ends.
    pub(super) direct: HashSet<String>,
    pub(super) report: Report,
    pub(super) quiet: Option<Task<()>>,
    pub(super) round: Option<Task<()>>,
    pub(super) reading: Option<Task<()>>,
    pub(super) fade: Option<Task<()>>,
    pub(super) retry: Option<Task<()>>,
    pub(super) listening: Option<Task<()>>,
    /// The watching ends when this goes.
    pub(super) guard: Option<Box<dyn Any + Send>>,
}

impl Watched {
    pub(super) fn new(files: Arc<dyn RemoteFs>, rules: Rules) -> Self {
        Self {
            files,
            rules,
            paused: false,
            off: None,
            known: None,
            pending: Noticed::default(),
            held: HashSet::new(),
            unsent: HashSet::new(),
            parked: false,
            queued: HashMap::new(),
            direct: HashSet::new(),
            report: Report::default(),
            quiet: None,
            round: None,
            reading: None,
            fade: None,
            retry: None,
            listening: None,
            guard: None,
        }
    }

    /// Takes the connection it goes on with.
    pub(super) fn connected_with(&mut self, files: Arc<dyn RemoteFs>) {
        self.parked = false;
        if Arc::ptr_eq(&self.files, &files) {
            return;
        }
        self.files = files;
        self.direct.clear();
        self.requeue();
    }

    /// Looks again at what could not be sent.
    pub(super) fn requeue(&mut self) {
        self.retry = None;
        for path in self.unsent.drain() {
            self.pending.paths.entry(path).or_default();
        }
    }

    /// Too much to send by itself; the user compares the pair around `changed` instead.
    pub(super) fn flooded(&mut self, count: Option<usize>, changed: Option<PathBuf>) {
        let changed = changed.or_else(|| self.rules.folders().into_iter().next());
        let pair = changed
            .as_deref()
            .and_then(|path| self.rules.links.pair_around(path));
        self.report.flood = pair.map(|(local, remote)| Flood {
            count,
            local: local.to_path_buf(),
            remote: remote.clone(),
        });
    }

    pub(super) fn is_changed(&self, file: &Found) -> bool {
        let known = self.known.as_ref().and_then(|known| known.get(&file.local));
        known.is_none_or(|seen| !seen.is_still(&file.now))
    }

    /// Takes in that `local` now is as the server has it.
    pub(super) fn settled(&mut self, local: PathBuf, now: Seen) {
        self.report.conflicts.remove(&local);
        if let Some(known) = &mut self.known {
            known.insert(local, now);
        }
    }

    /// The upload of a saved file, which replaces only what was just seen on the server.
    pub(super) fn plan(&mut self, file: Found, replaced: Option<Stamp>) -> PlannedFile {
        self.report.conflicts.remove(&file.local);
        self.queued
            .insert(file.target.as_str().to_owned(), file.now);
        PlannedFile {
            name: file.target.name().to_owned(),
            size: file.now.stamp.size,
            replaces_newer: None,
            job: Job::Upload {
                writing: if self.direct.contains(file.target.as_str()) {
                    Writing::Direct
                } else {
                    Writing::Beside
                },
                replace: replaced.map_or(Replace::Nothing, Replace::Only),
                from: file.local,
                to: file.target,
                keep: None,
            },
        }
    }
}

//! The rules of a comparison, applied to one folder at a time.

use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

use sluice_core::{
    CompareRules, Difference, Entry, EntryKind, Mark, RemotePath, Stamp, State, check_name,
    list_folder,
};

use super::{Answer, Comparison, Scan};
use crate::{RemoteError, plan::Skip};

/// A folder that still has to be looked at.
pub(super) struct Visit {
    /// Below the compared folders; empty for those themselves.
    path: String,
    pub(super) on: Sides,
}

impl Visit {
    pub(super) fn is_top(&self) -> bool {
        self.path.is_empty()
    }
}

/// Where a folder is.
pub(super) enum Sides {
    Both(PathBuf, RemotePath),
    Local(PathBuf),
    /// Only the server has it, so it is one line.
    Server(RemotePath, Stamp),
    /// Inside such a folder; its files are counted into the line of that number.
    Inside(RemotePath, usize),
}

/// What has been found so far, and what is left to do.
pub(super) struct Walk<'a> {
    rules: &'a CompareRules,
    scan: &'a Scan,
    waiting: VecDeque<Visit>,
    found: Comparison,
}

/// The path of `name` in the folder at `path`, both below the compared folders.
fn below(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path}/{name}")
    }
}

impl<'a> Walk<'a> {
    pub(super) fn new(
        rules: &'a CompareRules,
        scan: &'a Scan,
        local: PathBuf,
        remote: RemotePath,
    ) -> Self {
        let top = Visit {
            path: String::new(),
            on: Sides::Both(local, remote),
        };
        Self {
            rules,
            scan,
            waiting: VecDeque::from([top]),
            found: Comparison::default(),
        }
    }

    pub(super) fn next(&mut self) -> Option<Visit> {
        self.waiting.pop_front()
    }

    pub(super) fn finish(mut self) -> Comparison {
        let found = &mut self.found;
        found
            .differences
            .sort_by(|a, b| a.path.split('/').cmp(b.path.split('/')));
        found
            .left_out
            .sort_by(|(a, _), (b, _)| a.split('/').cmp(b.split('/')));
        self.found
    }

    pub(super) fn visit(&mut self, visit: Visit, answer: Answer) -> Result<(), RemoteError> {
        let server = match answer {
            Answer::Entries(entries) => entries,
            refused => {
                self.refused(visit, &refused);
                return Ok(());
            }
        };
        match visit.on {
            Sides::Both(local, remote) => {
                return self.merge(&visit.path, &local, Some(&remote), server);
            }
            Sides::Local(local) => return self.merge(&visit.path, &local, None, server),
            Sides::Server(folder, stamp) => {
                let row = self.found.differences.len();
                self.differs(Difference {
                    path: visit.path.clone(),
                    kind: EntryKind::Folder,
                    state: State::ServerOnly,
                    local: None,
                    server: Some(stamp),
                    contains: Some(0),
                });
                self.count(row, &visit.path, &folder, &server);
            }
            Sides::Inside(folder, row) => self.count(row, &visit.path, &folder, &server),
        }
        Ok(())
    }

    /// A server folder whose content stays unknown.
    fn refused(&mut self, visit: Visit, answer: &Answer) {
        let linked = matches!(answer, Answer::Linked);
        match visit.on {
            // A link inside a folder that is one line goes with it, as one file does.
            Sides::Inside(_, row) if linked => self.add_to(row),
            Sides::Inside(_, row) => self.found.differences[row].contains = None,
            _ if linked => self.skip(visit.path, Skip::LinkedFolder),
            _ => self.skip(visit.path, Skip::Unreadable),
        }
    }

    /// Counts what deleting a folder that only the server has would take with it, ignored
    /// names included.
    fn count(&mut self, row: usize, path: &str, folder: &RemotePath, entries: &[Entry]) {
        self.scan.folders.fetch_add(1, Ordering::Relaxed);
        for entry in entries {
            if entry.kind == EntryKind::File || entry.link {
                self.scan.files.fetch_add(1, Ordering::Relaxed);
                self.add_to(row);
            } else if let Some(child) = folder.join(&entry.name) {
                let path = below(path, &entry.name);
                let on = Sides::Inside(child, row);
                self.waiting.push_back(Visit { path, on });
            } else {
                self.found.differences[row].contains = None;
            }
        }
    }

    fn add_to(&mut self, row: usize) {
        if let Some(count) = &mut self.found.differences[row].contains {
            *count += 1;
        }
    }

    /// Puts both sides of the folder at `path` next to each other, name by name.
    fn merge(
        &mut self,
        path: &str,
        local: &Path,
        remote: Option<&RemotePath>,
        server: Vec<Entry>,
    ) -> Result<(), RemoteError> {
        let mut here = match list_folder(local) {
            Ok(entries) => entries,
            // Without it, everything on the server would look like it were only there.
            Err(error) if path.is_empty() => return Err(RemoteError::local(error)),
            Err(_) => {
                self.skip(path.to_owned(), Skip::Unreadable);
                return Ok(());
            }
        };
        self.scan.folders.fetch_add(1, Ordering::Relaxed);
        let ignore = &self.rules.ignore;
        here.retain(|entry| !ignore.matches(&entry.name));
        // A new folder with nothing to send still has to be created.
        if remote.is_none() && here.is_empty() {
            self.differs(Difference {
                path: path.to_owned(),
                kind: EntryKind::Folder,
                state: State::New,
                local: Some(Stamp::default()),
                server: None,
                contains: None,
            });
        }
        here.sort_by(|a, b| a.name.cmp(&b.name));
        let mut there: BTreeMap<String, Entry> = server
            .into_iter()
            .filter(|entry| !ignore.matches(&entry.name))
            .map(|entry| (entry.name.clone(), entry))
            .collect();
        for entry in here {
            let other = there.remove(&entry.name);
            let source = local.join(&entry.name);
            self.pair(path, source, remote, &entry, other.as_ref());
        }
        for entry in there.into_values() {
            self.server_only(path, remote, &entry);
        }
        Ok(())
    }

    /// Something of this PC, and what the server has of the same name.
    fn pair(
        &mut self,
        folder: &str,
        source: PathBuf,
        remote: Option<&RemotePath>,
        local: &Entry,
        server: Option<&Entry>,
    ) {
        let path = below(folder, &local.name);
        let target = remote.and_then(|folder| folder.join(&local.name));
        if remote.is_some() && target.is_none() {
            self.skip(path, Skip::UnsafeName);
        } else if server.is_some_and(|server| server.kind != local.kind) {
            self.skip(path, Skip::Clash);
        } else if local.kind == EntryKind::File {
            self.file(path, target.as_ref(), local, server);
        } else if local.link || server.is_some_and(|server| server.link) {
            self.skip(path, Skip::LinkedFolder);
        } else {
            let on = match target.filter(|_| server.is_some()) {
                Some(target) => Sides::Both(source, target),
                None => Sides::Local(source),
            };
            self.waiting.push_back(Visit { path, on });
        }
    }

    fn file(
        &mut self,
        path: String,
        target: Option<&RemotePath>,
        local: &Entry,
        server: Option<&Entry>,
    ) {
        self.scan.files.fetch_add(1, Ordering::Relaxed);
        let rules = self.rules;
        let mark = match target {
            Some(target) => rules.synced.compare(&rules.server, target, local, server),
            None => Some(Mark::New),
        };
        if let Some(mark) = mark {
            self.differs(Difference {
                path,
                kind: EntryKind::File,
                state: mark.into(),
                local: Some(Stamp::of(local)),
                server: server.map(Stamp::of),
                contains: None,
            });
        }
    }

    fn server_only(&mut self, folder: &str, remote: Option<&RemotePath>, entry: &Entry) {
        let path = below(folder, &entry.name);
        let target = remote
            .and_then(|folder| folder.join(&entry.name))
            .filter(|_| check_name(&entry.name).is_ok());
        let stamp = Stamp::of(entry);
        match target {
            None => self.skip(path, Skip::UnsafeName),
            Some(_) if entry.kind == EntryKind::File => {
                self.scan.files.fetch_add(1, Ordering::Relaxed);
                self.differs(Difference {
                    path,
                    kind: entry.kind,
                    state: State::ServerOnly,
                    local: None,
                    server: Some(stamp),
                    contains: None,
                });
            }
            Some(_) if entry.link => self.skip(path, Skip::LinkedFolder),
            Some(target) => {
                let on = Sides::Server(target, stamp);
                self.waiting.push_back(Visit { path, on });
            }
        }
    }

    fn differs(&mut self, difference: Difference) {
        self.found.differences.push(difference);
    }

    fn skip(&mut self, path: String, why: Skip) {
        self.found.left_out.push((path, why));
    }
}

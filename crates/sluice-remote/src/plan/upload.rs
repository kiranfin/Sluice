//! Planning an upload: walk this PC, look at the server.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use sluice_core::{CompareRules, Entry, EntryKind, RemotePath, Stamp, list_folder};

use super::{Folder, Plan, PlannedFile, Skip};
use crate::{Job, RemoteError, RemoteFs, Replace, Writing};

/// A server folder and what it holds now.
struct Target {
    path: RemotePath,
    /// By name, as a folder may hold many thousands.
    entries: HashMap<String, Entry>,
}

impl Target {
    /// Looks at `path`; a missing folder is planned to be created.
    async fn open(
        files: &dyn RemoteFs,
        path: RemotePath,
        plan: &mut Plan,
    ) -> Result<Self, RemoteError> {
        let entries = match files.list(path.clone()).await {
            Ok(entries) => entries,
            Err(RemoteError::NotFound) => {
                plan.folders.push(Folder::Server(path.clone()));
                Vec::new()
            }
            Err(error) => return Err(error),
        };
        let entries = entries.into_iter();
        let entries = entries.map(|entry| (entry.name.clone(), entry)).collect();
        Ok(Self { path, entries })
    }
}

struct Upload<'a> {
    files: &'a dyn RemoteFs,
    rules: &'a CompareRules,
    plan: Plan,
}

/// Plans copying `sources` into the server folder `into`. What the user picked is taken as
/// it is; inside picked folders the ignored names and the unchanged files stay behind.
///
/// # Errors
///
/// Fails if a folder of the server cannot be read.
pub async fn plan_upload(
    files: &dyn RemoteFs,
    sources: Vec<PathBuf>,
    into: RemotePath,
    rules: &CompareRules,
) -> Result<Plan, RemoteError> {
    let mut upload = Upload {
        files,
        rules,
        plan: Plan::default(),
    };
    let target = Target::open(files, into, &mut upload.plan).await?;
    for source in sources {
        upload.item(&source, &target, false).await?;
    }
    Ok(upload.plan)
}

impl Upload<'_> {
    async fn item(
        &mut self,
        source: &Path,
        target: &Target,
        nested: bool,
    ) -> Result<(), RemoteError> {
        let Some(name) = source.file_name().and_then(|name| name.to_str()) else {
            self.plan
                .skip(&source.display().to_string(), Skip::UnsafeName);
            return Ok(());
        };
        let (Ok(own), Ok(metadata)) = (fs::symlink_metadata(source), fs::metadata(source)) else {
            self.plan.skip(name, Skip::Unreadable);
            return Ok(());
        };
        let Some(to) = target.path.join(name) else {
            self.plan.skip(name, Skip::UnsafeName);
            return Ok(());
        };
        let existing = target.entries.get(name);
        if existing.is_some_and(|entry| (entry.kind == EntryKind::Folder) != metadata.is_dir()) {
            self.plan.skip(name, Skip::Clash);
            return Ok(());
        }
        if !metadata.is_dir() {
            self.file(source, name, to, existing, nested);
            return Ok(());
        }
        if nested && own.is_symlink() {
            self.plan.skip(name, Skip::LinkedFolder);
            return Ok(());
        }
        Box::pin(self.folder(source, name, to, existing.is_some())).await
    }

    async fn folder(
        &mut self,
        source: &Path,
        name: &str,
        to: RemotePath,
        exists: bool,
    ) -> Result<(), RemoteError> {
        let Ok(mut children) = list_folder(source) else {
            self.plan.skip(name, Skip::Unreadable);
            return Ok(());
        };
        children.sort_by(|a, b| a.name.cmp(&b.name));
        let target = if exists {
            Target::open(self.files, to, &mut self.plan).await?
        } else {
            self.plan.folders.push(Folder::Server(to.clone()));
            Target {
                path: to,
                entries: HashMap::new(),
            }
        };
        for child in children {
            if !self.rules.ignore.matches(&child.name) {
                self.item(&source.join(&child.name), &target, true).await?;
            }
        }
        Ok(())
    }

    fn file(
        &mut self,
        source: &Path,
        name: &str,
        to: RemotePath,
        existing: Option<&Entry>,
        nested: bool,
    ) {
        let stamp = list_stamp(source);
        // A file the user picked is sent whatever the server holds.
        if nested && self.is_there(name, stamp, &to, existing) {
            self.plan.unchanged += 1;
            return;
        }
        self.plan.files.push(PlannedFile {
            job: Job::Upload {
                from: source.to_owned(),
                to,
                writing: Writing::Beside,
                replace: Replace::Any,
                keep: None,
            },
            name: name.to_owned(),
            size: stamp.size,
            replaces_newer: existing
                .filter(|entry| Stamp::of(entry).is_newer_than(stamp))
                .map(|entry| entry.size),
        });
    }

    /// Whether the server already has this file of this PC.
    fn is_there(&self, name: &str, stamp: Stamp, to: &RemotePath, there: Option<&Entry>) -> bool {
        let local = Entry::file(name, stamp.size, stamp.modified);
        let rules = self.rules;
        rules
            .synced
            .compare(&rules.server, to, &local, there)
            .is_none()
    }
}

fn list_stamp(path: &Path) -> Stamp {
    let Ok(metadata) = fs::metadata(path) else {
        return Stamp::default();
    };
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_secs()).ok());
    Stamp {
        size: metadata.len(),
        modified,
    }
}

//! Changing the rights of files and folders on a server. Links are left out, because the
//! server would change what they point to.

use std::sync::atomic::{AtomicUsize, Ordering};

use sluice_core::{EntryKind, ModeChange, RemotePath, closes_folder};

use crate::{
    Control, RemoteError,
    wire::{NodeKind, Wire},
};

/// Which rights to change, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeJob {
    /// The folder the picked entries lie in.
    pub folder: RemotePath,
    /// The names of the picked entries.
    pub names: Vec<String>,
    /// What changes on the picked entries.
    pub picked: ModeChange,
    /// What changes on everything inside picked folders, only if asked for.
    pub inside: Option<Inside>,
}

/// Folders and files get their own rights, because a folder needs to be run to be entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inside {
    /// What changes on folders.
    pub folders: ModeChange,
    /// What changes on files.
    pub files: ModeChange,
}

/// Lets the app count along and stop a change.
#[derive(Debug, Default)]
pub struct ModeRun {
    changed: AtomicUsize,
    control: Control,
}

impl ModeRun {
    /// Stops before the next entry.
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// How many entries have their new rights so far.
    pub fn changed(&self) -> usize {
        self.changed.load(Ordering::Relaxed)
    }
}

/// What became of a change.
#[derive(Debug, Default)]
pub struct ModeReport {
    /// Entries that have the wanted rights now.
    pub changed: usize,
    /// Links that were left as they are.
    pub links: usize,
    /// Entries that did not get the wanted rights.
    pub missed: Vec<Missed>,
    /// Whether the user stopped it before the end.
    pub cancelled: bool,
}

/// One entry that did not get its rights.
#[derive(Debug)]
pub struct Missed {
    /// Its path below the folder of the job.
    pub name: String,
    /// Why not.
    pub why: Miss,
}

/// Why an entry did not get its rights.
#[derive(Debug)]
pub enum Miss {
    /// The server refused, or could not be asked.
    Refused(RemoteError),
    /// The server does not tell the rights it has now, so they cannot be kept in part.
    Unknown,
    /// The server said yes and kept other rights.
    Kept,
}

struct Target {
    path: RemotePath,
    name: String,
    folder: bool,
    old: Option<u32>,
}

/// An entry that was changed and the rights it should have now.
type Changed = (String, RemotePath, u32);

struct Walk<'a, W> {
    wire: &'a W,
    inside: Option<Inside>,
    run: &'a ModeRun,
    report: ModeReport,
}

/// Makes the change. An error means that it could not go on; what fails on single entries
/// is in the report.
pub(crate) async fn change_modes<W: Wire>(
    wire: &W,
    job: &ModeJob,
    run: &ModeRun,
) -> Result<ModeReport, RemoteError> {
    let mut walk = Walk {
        wire,
        inside: job.inside,
        run,
        report: ModeReport::default(),
    };
    let mut picked = Vec::new();
    for name in &job.names {
        if walk.stopped() {
            break;
        }
        let Some(path) = job.folder.join(name) else {
            continue;
        };
        if let Some(target) = walk.look(path, name).await? {
            picked.extend(walk.visit(target, job.picked).await?);
        }
    }
    walk.read_again(picked).await?;
    walk.report.cancelled = run.control.is_cancelled();
    Ok(walk.report)
}

/// Whether nothing else would work after this either.
fn ends_it(error: &RemoteError) -> bool {
    matches!(
        error,
        RemoteError::Disconnected | RemoteError::ChmodUnsupported
    )
}

impl<W: Wire> Walk<'_, W> {
    fn stopped(&self) -> bool {
        self.run.control.is_cancelled()
    }

    fn miss(&mut self, name: String, why: Miss) {
        self.report.missed.push(Missed { name, why });
    }

    fn fail(&mut self, name: String, error: RemoteError) -> Result<(), RemoteError> {
        if ends_it(&error) {
            return Err(error);
        }
        tracing::warn!(%error, "the rights of an entry were not changed");
        self.miss(name, Miss::Refused(error));
        Ok(())
    }

    /// What a picked entry is now; the listing on screen may be older.
    async fn look(&mut self, path: RemotePath, name: &str) -> Result<Option<Target>, RemoteError> {
        let node = match self.wire.peek(&path).await {
            Ok(Some(node)) => node,
            Ok(None) => return self.fail(name.into(), RemoteError::NotFound).map(|()| None),
            Err(error) => return self.fail(name.into(), error).map(|()| None),
        };
        let folder = node.kind == NodeKind::Folder;
        if node.kind == NodeKind::Link || (folder && self.wire.is_linked_folder(&path).await?) {
            self.report.links += 1;
            return Ok(None);
        }
        Ok(Some(Target {
            path,
            name: name.into(),
            folder,
            old: node.permissions,
        }))
    }

    /// Changes one entry and what is in it. A folder that shuts its owner out comes after
    /// its content, any other before it.
    async fn visit(
        &mut self,
        target: Target,
        change: ModeChange,
    ) -> Result<Option<Changed>, RemoteError> {
        let mode = change.result_for(target.old);
        let enter = target.folder && self.inside.is_some();
        let last = enter && mode.is_some_and(|mode| closes_folder(target.old, mode));
        if last {
            Box::pin(self.enter(&target)).await?;
        }
        let changed = self.set(&target, mode).await?;
        if enter && !last {
            Box::pin(self.enter(&target)).await?;
        }
        Ok(changed)
    }

    async fn set(
        &mut self,
        target: &Target,
        mode: Option<u32>,
    ) -> Result<Option<Changed>, RemoteError> {
        if self.stopped() {
            return Ok(None);
        }
        let Some(mode) = mode else {
            self.miss(target.name.clone(), Miss::Unknown);
            return Ok(None);
        };
        if target.old != Some(mode) {
            let set = self.wire.set_attributes(&target.path, None, Some(mode));
            if let Err(error) = set.await {
                self.fail(target.name.clone(), error)?;
                return Ok(None);
            }
        }
        self.report.changed += 1;
        self.run.changed.fetch_add(1, Ordering::Relaxed);
        Ok(Some((target.name.clone(), target.path.clone(), mode)))
    }

    async fn enter(&mut self, folder: &Target) -> Result<(), RemoteError> {
        let Some(inside) = self.inside else {
            return Ok(());
        };
        if self.stopped() {
            return Ok(());
        }
        let entries = match self.wire.list(&folder.path).await {
            Ok(entries) => entries,
            Err(error) => return self.fail(folder.name.clone(), error),
        };
        for entry in entries {
            if self.stopped() {
                break;
            }
            let Some(path) = folder.path.join(&entry.name) else {
                continue;
            };
            let is_folder = entry.kind == EntryKind::Folder;
            if entry.link || (is_folder && self.wire.is_linked_folder(&path).await?) {
                self.report.links += 1;
                continue;
            }
            let target = Target {
                name: format!("{}/{}", folder.name, entry.name),
                path,
                folder: is_folder,
                old: entry.permissions,
            };
            let change = if is_folder {
                inside.folders
            } else {
                inside.files
            };
            self.visit(target, change).await?;
        }
        Ok(())
    }

    /// Servers may say yes and keep other rights, so the picked entries are read again.
    async fn read_again(&mut self, picked: Vec<Changed>) -> Result<(), RemoteError> {
        for (name, path, mode) in picked {
            let got = match self.wire.peek(&path).await {
                Ok(node) => node.and_then(|node| node.permissions),
                Err(error) if ends_it(&error) => return Err(error),
                Err(error) => {
                    tracing::warn!(%error, "the new rights could not be read");
                    None
                }
            };
            if got.is_some_and(|got| got != mode) {
                self.report.changed -= 1;
                self.miss(name, Miss::Kept);
            }
        }
        Ok(())
    }
}

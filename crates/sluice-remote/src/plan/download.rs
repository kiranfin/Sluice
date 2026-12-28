//! Planning a download: walk the server, look at this PC. Every name from the server is
//! checked before it becomes part of a local path.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use sluice_core::{Entry, EntryKind, RemotePath, Stamp, check_name, list_folder};

use super::{Folder, Plan, PlannedFile, Skip};
use crate::{Job, RemoteError, RemoteFs};

/// A folder of this PC and what it holds now.
struct Target {
    path: PathBuf,
    /// By name in lower case, as a folder may hold many thousands.
    entries: HashMap<String, Entry>,
    /// Names already planned, in lower case: Windows does not tell them apart.
    taken: HashSet<String>,
}

impl Target {
    /// Looks at `path`; a missing folder is planned to be created.
    fn open(path: PathBuf, plan: &mut Plan) -> Self {
        let entries = list_folder(&path).unwrap_or_else(|_| {
            plan.folders.push(Folder::Local(path.clone()));
            Vec::new()
        });
        let entries = entries.into_iter();
        let entries = entries.map(|entry| (entry.name.to_lowercase(), entry));
        Self {
            path,
            entries: entries.collect(),
            taken: HashSet::new(),
        }
    }
}

/// Plans copying `picked`, which lie in the server folder `from`, into the folder `into`.
///
/// # Errors
///
/// Fails if a folder of the server cannot be read.
pub async fn plan_download(
    files: &dyn RemoteFs,
    from: RemotePath,
    picked: Vec<Entry>,
    into: PathBuf,
) -> Result<Plan, RemoteError> {
    let mut plan = Plan::default();
    let mut target = Target::open(into, &mut plan);
    for entry in picked {
        item(files, &mut plan, &from, entry, &mut target, false).await?;
    }
    Ok(plan)
}

async fn item(
    files: &dyn RemoteFs,
    plan: &mut Plan,
    from: &RemotePath,
    entry: Entry,
    target: &mut Target,
    nested: bool,
) -> Result<(), RemoteError> {
    let name = entry.name.as_str();
    let Some(source) = from.join(name).filter(|_| check_name(name).is_ok()) else {
        plan.skip(name, Skip::UnsafeName);
        return Ok(());
    };
    let folded = name.to_lowercase();
    let existing = target.entries.get(&folded);
    let clash = existing.is_some_and(|known| known.kind != entry.kind);
    if clash || !target.taken.insert(folded) {
        plan.skip(name, Skip::Clash);
        return Ok(());
    }
    let to = target.path.join(name);
    if entry.kind == EntryKind::File {
        let replaces_newer = existing
            .filter(|known| Stamp::of(known).is_newer_than(Stamp::of(&entry)))
            .map(|known| known.size);
        plan.files.push(PlannedFile {
            job: Job::Download {
                from: source,
                to,
                root: false,
            },
            name: entry.name,
            size: entry.size,
            replaces_newer,
        });
        return Ok(());
    }
    // Asked second, because it takes the server a moment.
    if nested && (entry.link || files.is_linked_folder(source.clone()).await?) {
        plan.skip(name, Skip::LinkedFolder);
        return Ok(());
    }
    Box::pin(folder(files, plan, source, &to)).await
}

async fn folder(
    files: &dyn RemoteFs,
    plan: &mut Plan,
    from: RemotePath,
    to: &Path,
) -> Result<(), RemoteError> {
    let mut children = files.list(from.clone()).await?;
    children.sort_by(|a, b| a.name.cmp(&b.name));
    let mut target = Target::open(to.to_owned(), plan);
    for child in children {
        item(files, plan, &from, child, &mut target, true).await?;
    }
    Ok(())
}

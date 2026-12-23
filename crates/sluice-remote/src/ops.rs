//! Changes to the folders of a server, built from single steps.

use sluice_core::{Entry, EntryKind, RemotePath};

use crate::{
    RemoteError,
    transfer::part_name,
    wire::{NodeKind, Wire},
};

/// Creates `folder` and everything missing above it.
pub(crate) async fn make_folders<W: Wire>(
    wire: &W,
    folder: &RemotePath,
) -> Result<(), RemoteError> {
    let mut missing = Vec::new();
    let mut current = Some(folder.clone());
    while let Some(path) = current {
        match wire.stat(&path).await? {
            Some(node) if node.kind == NodeKind::Folder => break,
            Some(_) => return Err(RemoteError::AlreadyExists),
            None => current = path.parent(),
        }
        missing.push(path);
    }
    for path in missing.iter().rev() {
        if let Err(error) = wire.make_folder(path).await {
            // Another transfer may have been quicker.
            let there = wire.stat(path).await?;
            if !there.is_some_and(|node| node.kind == NodeKind::Folder) {
                return Err(error);
            }
        }
    }
    Ok(())
}

/// Renames without ever replacing something.
pub(crate) async fn rename_new<W: Wire>(
    wire: &W,
    from: &RemotePath,
    to: &RemotePath,
) -> Result<(), RemoteError> {
    if wire.peek(to).await?.is_some() {
        return Err(RemoteError::AlreadyExists);
    }
    wire.rename(from, to).await
}

/// Removes a file, or a folder with everything in it. A link is removed itself.
pub(crate) async fn remove<W: Wire>(wire: &W, path: &RemotePath) -> Result<(), RemoteError> {
    // Looked at again, so that a folder that has turned into a link is not followed.
    match wire.peek(path).await?.ok_or(RemoteError::NotFound)?.kind {
        NodeKind::Folder => remove_tree(wire, path).await,
        NodeKind::File | NodeKind::Link => wire.remove_file(path).await,
    }
}

async fn remove_tree<W: Wire>(wire: &W, folder: &RemotePath) -> Result<(), RemoteError> {
    for Entry {
        name, kind, link, ..
    } in wire.list(folder).await?
    {
        let Some(child) = folder.join(&name) else {
            continue;
        };
        if kind == EntryKind::Folder && !link {
            Box::pin(remove(wire, &child)).await?;
        } else {
            wire.remove_file(&child).await?;
        }
    }
    wire.remove_folder(folder).await
}

/// Moves the finished temporary file over its target.
pub(crate) async fn put_in_place<W: Wire>(
    wire: &W,
    part: &RemotePath,
    target: &RemotePath,
    exists: bool,
) -> Result<(), RemoteError> {
    if wire.replace(part, target).await? {
        return Ok(());
    }
    if !exists {
        return wire.rename(part, target).await;
    }
    // The server cannot replace in one step: keep the old file until the new one is there.
    let folder = target.parent().unwrap_or_else(RemotePath::root);
    let old = folder.join(&part_name()).ok_or(RemoteError::NotFound)?;
    wire.rename(target, &old).await?;
    if let Err(error) = wire.rename(part, target).await {
        wire.rename(&old, target).await?;
        return Err(error);
    }
    if let Err(error) = wire.remove_file(&old).await {
        tracing::warn!(%error, path = old.as_str(), "old copy left behind");
    }
    Ok(())
}

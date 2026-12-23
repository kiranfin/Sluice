//! Changes to the folders of a server, built from single steps.

use sluice_core::{Entry, EntryKind, RemotePath};

use crate::{
    RemoteError,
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
    // A link that looks like a folder is removed itself and never entered.
    if wire.is_linked_folder(folder).await? {
        return wire.remove_file(folder).await;
    }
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

/// Whether `real`, where the server says a folder is, is the folder `name` directly inside
/// `above`. Anything else got there through a link. Windows servers may change the case.
pub(crate) fn lies_directly_below(real: &str, above: &str, name: &str) -> bool {
    let expected = format!("{}/{name}", above.trim_end_matches('/'));
    real.trim_end_matches('/').to_lowercase() == expected.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_folder_itself_is_directly_below() {
        assert!(lies_directly_below("/srv/www/assets", "/srv/www", "assets"));
        assert!(lies_directly_below("/assets/", "/", "assets"));
        assert!(lies_directly_below("/Srv/Www/Assets", "/srv/www", "assets"));
        assert!(!lies_directly_below("/srv/shared", "/srv/www", "assets"));
        assert!(!lies_directly_below(
            "/srv/other/assets",
            "/srv/www",
            "assets"
        ));
        assert!(!lies_directly_below("/srv/www", "/srv/www", "assets"));
    }
}

//! Saving the old file on this PC before an upload replaces it.

use sluice_core::{Draft, RemotePath, Replaced, ServerId, Stamp, Vault, VersionRules};
use tokio::{fs::File, io::AsyncReadExt as _};

use super::{Upload, place::stamp_of};
use crate::{
    RemoteError,
    transfer::{
        Control,
        copy::{CopyError, copy},
    },
    wire::{Node, Wire},
};

/// Where the old content of a file goes before an upload replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keep {
    /// The versions on this PC.
    pub vault: Vault,
    /// The server the upload goes to.
    pub server: ServerId,
    /// How much may be kept.
    pub rules: VersionRules,
}

/// Why a file was replaced without a version of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unkept {
    /// It is larger than the limit, held here in megabytes.
    TooLarge(u32),
    /// The server does not let it be read.
    Unreadable,
}

impl Keep {
    /// Saves the file at `target` as a version of `path`, which may be a link to it.
    pub(super) async fn save<W: Wire>(
        &self,
        wire: &W,
        path: &RemotePath,
        target: &RemotePath,
        old: Node,
    ) -> Result<Option<Unkept>, RemoteError> {
        let largest = self.rules.largest();
        let draft = match self.draft(old.size)? {
            Ok(draft) => draft,
            Err(unkept) => return Ok(Some(unkept)),
        };
        let reader = match wire.reader(target, 0).await {
            // We know the file is there, so both mean that it is kept from us.
            Err(RemoteError::PermissionDenied | RemoteError::NotFound) => {
                return Ok(Some(Unkept::Unreadable));
            }
            opened => opened?,
        };
        let mut file = File::create(draft.path()).await.map_err(no_room)?;
        // One more than allowed tells a file that has grown meanwhile.
        let mut reader = reader.take(largest + 1);
        copy(&mut reader, &mut file, &Control::default())
            .await
            .map_err(|error| match error {
                CopyError::Source(error) => RemoteError::Protocol(error.to_string()),
                CopyError::Target(error) => no_room(error),
            })?;
        // Closes the server's end, before the connection does something else.
        drop(reader);
        let arrived = file.metadata().await.map_err(no_room)?.len();
        drop(file);
        if arrived > largest {
            return Ok(Some(self.too_large()));
        }
        if arrived < old.size {
            return Err(RemoteError::Incomplete {
                expected: old.size,
                actual: arrived,
            });
        }
        self.store(draft, path, old.modified).await?;
        Ok(None)
    }

    fn too_large(&self) -> Unkept {
        Unkept::TooLarge(self.rules.largest_mb)
    }

    /// Where the old content of this size goes, unless it is too large to be kept.
    pub(crate) fn draft(&self, size: u64) -> Result<Result<Draft, Unkept>, RemoteError> {
        if size > self.rules.largest() {
            return Ok(Err(self.too_large()));
        }
        self.vault.draft().map(Ok).map_err(no_room)
    }

    /// Takes a complete old content of `path` into the versions.
    pub(crate) async fn store(
        &self,
        draft: Draft,
        path: &RemotePath,
        modified: Option<i64>,
    ) -> Result<(), RemoteError> {
        let (vault, server, rules) = (self.vault.clone(), self.server.clone(), self.rules);
        let path = path.clone();
        let kept = tokio::task::spawn_blocking(move || {
            let replaced = Replaced {
                server: &server,
                path: path.as_str(),
                modified,
            };
            vault.keep(&draft, replaced, rules)
        });
        kept.await.map_err(no_room)?.map_err(no_room)
    }
}

/// What was at the target when the old file was looked after; `None` if nothing.
#[derive(Clone, Copy)]
pub(super) struct Looked(Option<Stamp>);

impl Upload {
    /// Saves what is about to be replaced. A file that is written into directly is saved
    /// once only, because half of the new one must never pass for the old one.
    pub(super) async fn keep_old<W: Wire>(
        &mut self,
        wire: &W,
        target: &RemotePath,
        existing: Option<Node>,
    ) -> Result<(), RemoteError> {
        let found = existing.map(stamp_of);
        if self
            .looked
            .is_some_and(|Looked(seen)| self.direct || seen == found)
        {
            return Ok(());
        }
        if let (Some(keep), Some(old)) = (&self.keep, existing) {
            self.unkept = keep.save(wire, &self.to, target, old).await?;
        }
        self.looked = Some(Looked(found));
        Ok(())
    }
}

/// The old content could not be saved, so nothing may be replaced.
pub(crate) fn no_room(error: impl std::fmt::Display) -> RemoteError {
    RemoteError::NoVersion(error.to_string())
}

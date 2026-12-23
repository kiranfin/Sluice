//! Writes next to the target, checks the size, then renames over it.

use std::{io::SeekFrom, path::PathBuf, time::UNIX_EPOCH};

use sluice_core::{RemotePath, Stamp};
use tokio::{fs::File, io::AsyncSeekExt};

use super::{
    Control, Receipt, Replace, Task,
    copy::{CopyError, copy},
    part_name,
};
use crate::{
    RemoteError, ops,
    wire::{Node, NodeKind, Wire, Writer},
};

pub(super) struct Upload {
    from: PathBuf,
    to: RemotePath,
    direct: bool,
    replace: Replace,
    /// Writing into the file itself has begun, so it no longer is what it was.
    begun: bool,
    /// The temporary file of an earlier attempt and the source it was made from.
    part: Option<(RemotePath, Stamp)>,
}

/// A complete copy that is not yet in place.
pub(super) struct Sent {
    target: RemotePath,
    written: RemotePath,
    existing: Option<Node>,
    source: Stamp,
}

/// Opens the source and reads its size and time.
async fn open_source(path: &PathBuf) -> Result<(File, Stamp), RemoteError> {
    let file = File::open(path).await.map_err(RemoteError::local)?;
    let metadata = file.metadata().await.map_err(RemoteError::local)?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_secs()).ok());
    let stamp = Stamp {
        size: metadata.len(),
        modified,
    };
    Ok((file, stamp))
}

impl Upload {
    pub(super) fn new(from: PathBuf, to: RemotePath, direct: bool, replace: Replace) -> Self {
        Self {
            from,
            to,
            direct,
            replace,
            begun: false,
            part: None,
        }
    }

    /// Stops if the server no longer holds what this upload may replace.
    fn check(&self, existing: Option<Node>) -> Result<(), RemoteError> {
        let found = existing.map(|node| Stamp {
            size: node.size,
            modified: node.modified,
        });
        let allowed = match self.replace {
            Replace::Any => true,
            Replace::Only(expected) => found == Some(expected),
            Replace::Nothing => found.is_none(),
        };
        if allowed || self.begun {
            Ok(())
        } else {
            Err(RemoteError::Changed(found))
        }
    }

    /// The file to replace, and what is there now. A link is followed, so that it stays one.
    async fn target<W: Wire>(&self, wire: &W) -> Result<(RemotePath, Option<Node>), RemoteError> {
        let (target, existing) = match wire.peek(&self.to).await? {
            Some(node) if node.kind == NodeKind::Link => {
                let real = wire.resolve(&self.to).await?;
                let existing = wire.stat(&real).await?;
                (real, existing)
            }
            seen => (self.to.clone(), seen),
        };
        if existing.is_some_and(|node| node.kind == NodeKind::Folder) {
            return Err(RemoteError::AlreadyExists);
        }
        Ok((target, existing))
    }

    /// Where to write, and how much of it an earlier attempt already brought.
    async fn resume<W: Wire>(
        &mut self,
        wire: &W,
        target: &RemotePath,
        source: Stamp,
    ) -> Result<(RemotePath, u64), RemoteError> {
        if self.direct {
            return Ok((target.clone(), 0));
        }
        if let Some((part, made_from)) = &self.part
            && *made_from == source
        {
            // Our own temporary file, so never a link.
            let there = wire.stat(part).await?.map_or(0, |node| node.size);
            let kept = there.min(source.size).saturating_sub(wire.rewind());
            return Ok((part.clone(), kept));
        }
        let folder = target.parent().unwrap_or_else(RemotePath::root);
        let part = folder.join(&part_name()).ok_or(RemoteError::NotFound)?;
        Ok((part, 0))
    }

    /// Opens the file the copy goes into, and says from where it is written.
    async fn open<W: Wire>(
        &mut self,
        wire: &W,
        target: &RemotePath,
        source: Stamp,
    ) -> Result<(RemotePath, u64, Writer), RemoteError> {
        let (written, offset) = self.resume(wire, target, source).await?;
        match wire.writer(&written, offset).await {
            // Not every server continues an upload: ProFTPD does not unless told to.
            Err(RemoteError::Protocol(why)) if offset > 0 && wire.is_alive() => {
                tracing::warn!(%why, "the upload starts over");
                self.discard(wire).await;
                let (written, offset) = self.resume(wire, target, source).await?;
                let writer = wire.writer(&written, offset).await?;
                Ok((written, offset, writer))
            }
            opened => Ok((written, offset, opened?)),
        }
    }
}

impl<W: Wire> Task<W> for Upload {
    type Sent = Sent;

    async fn send(&mut self, wire: &W, control: &Control) -> Result<Sent, RemoteError> {
        let (mut file, source) = open_source(&self.from).await?;
        let (target, existing) = self.target(wire).await?;
        self.check(existing)?;
        let (written, offset, mut writer) = match self.open(wire, &target, source).await {
            // Only the folder is closed to us if the file itself exists.
            Err(RemoteError::PermissionDenied) if !self.direct && existing.is_some() => {
                return Err(RemoteError::NeedsDirectWrite);
            }
            opened => opened?,
        };
        if self.direct {
            self.begun = true;
        } else {
            self.part = Some((written.clone(), source));
        }
        file.seek(SeekFrom::Start(offset))
            .await
            .map_err(RemoteError::local)?;
        control.start(offset, source.size);
        copy(&mut file, &mut writer, control)
            .await
            .map_err(|error| match error {
                CopyError::Source(error) => RemoteError::local(error),
                CopyError::Target(error) => RemoteError::Protocol(error.to_string()),
            })?;
        Ok(Sent {
            target,
            written,
            existing,
            source,
        })
    }

    async fn commit(&mut self, wire: &W, sent: Sent) -> Result<Receipt, RemoteError> {
        let arrived = wire.stat(&sent.written).await?.map_or(0, |node| node.size);
        if arrived != sent.source.size {
            return Err(RemoteError::Incomplete {
                expected: sent.source.size,
                actual: arrived,
            });
        }
        let permissions = sent.existing.and_then(|node| node.permissions);
        let attributes = wire.set_attributes(&sent.written, sent.source.modified, permissions);
        if let Err(error) = attributes.await {
            // The content is right; the comparison remembers the times instead.
            tracing::warn!(%error, "time and permissions were not set");
        }
        if !self.direct {
            // Looked at again, because a long upload leaves time for another change.
            self.check(wire.stat(&sent.target).await?)?;
            let exists = sent.existing.is_some();
            ops::put_in_place(wire, &sent.written, &sent.target, exists).await?;
            self.part = None;
        }
        let server = wire.stat(&sent.target).await?;
        let server = server.map_or(sent.source, |node| Stamp {
            size: node.size,
            modified: node.modified,
        });
        Ok(Receipt {
            local: sent.source,
            server,
        })
    }

    fn has_leftover(&self) -> bool {
        self.part.is_some()
    }

    async fn discard(&mut self, wire: &W) {
        if let Some((part, _)) = self.part.take()
            && let Err(error) = wire.remove_file(&part).await
        {
            tracing::warn!(%error, path = part.as_str(), "temporary file left behind");
        }
    }
}

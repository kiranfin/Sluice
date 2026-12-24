//! Writes next to the target, checks the size, then renames over it.

mod fresh;
mod keep;
mod place;

use std::{io::SeekFrom, path::PathBuf, time::UNIX_EPOCH};

use sluice_core::{RemotePath, Stamp};
use tokio::{fs::File, io::AsyncSeekExt};

pub use self::keep::{Keep, Unkept};
use self::{
    keep::Looked,
    place::{Placing, stamp_of},
};
use super::{
    Control, Receipt, Replace, Task,
    copy::{CopyError, copy},
    part_name,
};
use crate::{
    DirectWrite, RemoteError,
    wire::{Node, NodeKind, Wire, Writer},
};

pub(super) struct Upload {
    from: PathBuf,
    to: RemotePath,
    direct: bool,
    replace: Replace,
    keep: Option<Keep>,
    /// The old file that has been looked after, once an attempt got that far.
    looked: Option<Looked>,
    /// Why that one was not saved.
    unkept: Option<Unkept>,
    /// Writing into the file itself has begun, so it no longer is what it was.
    begun: bool,
    /// The temporary file of an earlier attempt and the source it was made from.
    part: Option<(RemotePath, Stamp)>,
    /// Set while the copy is being moved to its target.
    placing: Option<Placing>,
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
    pub(super) fn new(
        from: PathBuf,
        to: RemotePath,
        direct: bool,
        replace: Replace,
        keep: Option<Keep>,
    ) -> Self {
        Self {
            from,
            to,
            direct,
            replace,
            keep,
            looked: None,
            unkept: None,
            begun: false,
            part: None,
            placing: None,
        }
    }

    /// Stops if the server no longer holds what this upload may replace.
    fn check(&self, existing: Option<Node>) -> Result<(), RemoteError> {
        let found = existing.map(stamp_of);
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
        existing: Option<Node>,
        source: Stamp,
    ) -> Result<(RemotePath, u64, Writer), RemoteError> {
        let (mut written, mut offset) = self.resume(wire, target, source).await?;
        if offset > 0 {
            match wire.writer(&written, offset).await {
                // Not every server continues an upload: ProFTPD does not unless told to.
                Err(RemoteError::Protocol(why)) if wire.is_alive() => {
                    tracing::warn!(%why, "the upload starts over");
                    self.discard(wire).await;
                    (written, offset) = self.resume(wire, target, source).await?;
                }
                opened => return Ok((written, offset, opened?)),
            }
        }
        if let Some(old) = existing
            && !self.direct
        {
            fresh::create(wire, &written).await?;
            self.part = Some((written.clone(), source));
            fresh::take_over(wire, &written, old).await?;
        }
        let writer = wire.writer(&written, offset).await?;
        Ok((written, offset, writer))
    }

    /// Moves the finished temporary file to its target.
    async fn place<W: Wire>(&mut self, wire: &W, sent: &Sent) -> Result<(), RemoteError> {
        // Looked at again, because a long upload leaves time for another change.
        self.check(wire.stat(&sent.target).await?)?;
        let stamp = wire.stat(&sent.written).await?.map(stamp_of);
        let placing = self.placing.insert(Placing {
            target: sent.target.clone(),
            written: sent.written.clone(),
            stamp: stamp.ok_or(RemoteError::NotFound)?,
            source: sent.source,
            aside: None,
        });
        placing.put(wire, sent.existing.is_some()).await?;
        self.part = None;
        Ok(())
    }
}

impl<W: Wire> Task<W> for Upload {
    type Sent = Sent;

    async fn settle(&mut self, wire: &W) -> Result<Option<Receipt>, RemoteError> {
        let Some(placing) = &self.placing else {
            return Ok(None);
        };
        let arrived = placing.settle(wire).await?;
        let source = placing.source;
        self.placing = None;
        let unkept = self.unkept;
        Ok(arrived.map(|server| {
            self.part = None;
            Receipt {
                local: source,
                server,
                unkept,
            }
        }))
    }

    async fn send(&mut self, wire: &W, control: &Control) -> Result<Sent, RemoteError> {
        let (mut file, source) = open_source(&self.from).await?;
        let (target, existing) = self.target(wire).await?;
        self.check(existing)?;
        // Before anything is written, which also covers writing into the file itself.
        self.keep_old(wire, &target, existing).await?;
        let opened = self.open(wire, &target, existing, source).await;
        let (written, offset, mut writer) = match opened {
            // Only the folder is closed to us if the file itself exists.
            Err(RemoteError::PermissionDenied) if !self.direct && existing.is_some() => {
                return Err(RemoteError::NeedsDirectWrite(DirectWrite::ClosedFolder));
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
            self.place(wire, &sent).await?;
        }
        let server = wire.stat(&sent.target).await?;
        let server = server.map_or(sent.source, stamp_of);
        self.placing = None;
        Ok(Receipt {
            local: sent.source,
            server,
            unkept: self.unkept,
        })
    }

    fn has_leftover(&self) -> bool {
        self.part.is_some() || self.placing.is_some()
    }

    fn stranded(&self) -> Option<RemoteError> {
        let aside = self.placing.as_ref()?.aside.as_ref()?;
        Some(RemoteError::SetAside(aside.as_str().to_owned()))
    }

    async fn discard(&mut self, wire: &W) {
        if let Some((part, _)) = self.part.take()
            && let Err(error) = wire.remove_file(&part).await
        {
            tracing::warn!(%error, path = part.as_str(), "temporary file left behind");
        }
    }
}

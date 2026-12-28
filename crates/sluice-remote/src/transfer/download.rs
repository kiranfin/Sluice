//! Writes next to the target, checks the size, then renames over it.

use std::{
    io::SeekFrom,
    path::{Path, PathBuf},
};

use sluice_core::{RemotePath, Stamp};
use tokio::{
    fs::{File, OpenOptions},
    io::AsyncSeekExt,
};

use super::{
    Control, Receipt, Task,
    copy::{CopyError, copy},
    local::{put_in_place, remove_part, target_of},
    part_name,
};
use crate::{
    RemoteError,
    wire::{NodeKind, Wire},
};

pub(super) struct Download {
    from: RemotePath,
    to: PathBuf,
    /// The temporary file of an earlier attempt and the source it was made from.
    part: Option<(PathBuf, Stamp)>,
}

/// A complete copy that is not yet in place.
pub(super) struct Sent {
    target: PathBuf,
    written: PathBuf,
    source: Stamp,
}

impl Download {
    pub(super) fn new(from: RemotePath, to: PathBuf) -> Self {
        Self {
            from,
            to,
            part: None,
        }
    }

    /// Opens the temporary file, keeping what an earlier attempt brought if the source is
    /// still the same.
    async fn open_part(
        &mut self,
        target: &Path,
        source: Stamp,
        rewind: u64,
    ) -> Result<(PathBuf, File, u64), RemoteError> {
        let (path, resumed) = match &self.part {
            Some((path, made_from)) if *made_from == source => (path.clone(), true),
            _ => (target.with_file_name(part_name()), false),
        };
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .await
            .map_err(RemoteError::local)?;
        self.part = Some((path.clone(), source));
        let there = file.metadata().await.map_err(RemoteError::local)?.len();
        let offset = if resumed {
            there.min(source.size).saturating_sub(rewind)
        } else {
            0
        };
        file.set_len(offset).await.map_err(RemoteError::local)?;
        file.seek(SeekFrom::Start(offset))
            .await
            .map_err(RemoteError::local)?;
        Ok((path, file, offset))
    }
}

impl<W: Wire> Task<W> for Download {
    type Sent = Sent;

    async fn send(&mut self, wire: &W, control: &Control) -> Result<Sent, RemoteError> {
        let node = wire.stat(&self.from).await?.ok_or(RemoteError::NotFound)?;
        if node.kind == NodeKind::Folder {
            return Err(RemoteError::AlreadyExists);
        }
        let source = Stamp {
            size: node.size,
            modified: node.modified,
        };
        let target = target_of(&self.to).await?;
        let (written, mut file, offset) = self.open_part(&target, source, wire.rewind()).await?;
        let mut reader = wire.reader(&self.from, offset).await?;
        control.start(offset, source.size);
        copy(&mut reader, &mut file, control)
            .await
            .map_err(|error| match error {
                CopyError::Source(error) => RemoteError::Protocol(error.to_string()),
                CopyError::Target(error) => RemoteError::local(error),
            })?;
        Ok(Sent {
            target,
            written,
            source,
        })
    }

    async fn commit(&mut self, _: &W, sent: Sent) -> Result<Receipt, RemoteError> {
        let receipt = put_in_place(&sent.written, &sent.target, sent.source).await?;
        self.part = None;
        Ok(receipt)
    }

    async fn discard_local(&mut self) {
        if let Some((part, _)) = self.part.take() {
            remove_part(&part).await;
        }
    }
}

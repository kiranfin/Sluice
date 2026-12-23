//! Writes next to the target, checks the size, then renames over it.

use std::{
    io::SeekFrom,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use sluice_core::{RemotePath, Stamp};
use tokio::{
    fs::{self, File, OpenOptions},
    io::AsyncSeekExt,
};

use super::{
    Control, Receipt, Task,
    copy::{CopyError, copy},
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

/// The file a link stands for, so that the link stays one.
async fn target_of(path: &Path) -> Result<PathBuf, RemoteError> {
    match fs::symlink_metadata(path).await {
        Ok(metadata) if metadata.is_symlink() => {
            fs::canonicalize(path).await.map_err(RemoteError::local)
        }
        _ => Ok(path.to_owned()),
    }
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
        let file = File::options()
            .write(true)
            .open(&sent.written)
            .await
            .map_err(RemoteError::local)?;
        let arrived = file.metadata().await.map_err(RemoteError::local)?.len();
        if arrived != sent.source.size {
            return Err(RemoteError::Incomplete {
                expected: sent.source.size,
                actual: arrived,
            });
        }
        let time = sent
            .source
            .modified
            .and_then(|seconds| u64::try_from(seconds).ok())
            .map(|seconds| UNIX_EPOCH + Duration::from_secs(seconds));
        if let Some(time) = time {
            file.into_std()
                .await
                .set_modified(time)
                .map_err(RemoteError::local)?;
        }
        fs::rename(&sent.written, &sent.target)
            .await
            .map_err(RemoteError::local)?;
        self.part = None;
        Ok(Receipt {
            local: sent.source,
            server: sent.source,
        })
    }

    fn has_leftover(&self) -> bool {
        self.part.is_some()
    }

    async fn discard(&mut self, _: &W) {
        if let Some((part, _)) = self.part.take()
            && let Err(error) = fs::remove_file(&part).await
        {
            tracing::warn!(%error, path = %part.display(), "temporary file left behind");
        }
    }
}

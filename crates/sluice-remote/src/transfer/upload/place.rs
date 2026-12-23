//! Moving the finished temporary file over its target. A lost connection can leave this half
//! done, so how far it came is remembered and put right before anything else happens.

use sluice_core::{RemotePath, Stamp};

use crate::{
    RemoteError,
    transfer::aside_name,
    wire::{Node, Wire},
};

pub(super) fn stamp_of(node: Node) -> Stamp {
    Stamp {
        size: node.size,
        modified: node.modified,
    }
}

/// A finished copy on its way to its target.
pub(super) struct Placing {
    pub(super) target: RemotePath,
    /// The temporary file.
    pub(super) written: RemotePath,
    /// The temporary file as the server described it, to know it again under another name.
    pub(super) stamp: Stamp,
    /// The file on this PC it was made from.
    pub(super) source: Stamp,
    /// Where the old file went, if the server cannot replace in one step.
    pub(super) aside: Option<RemotePath>,
}

impl Placing {
    /// Moves the temporary file over the target; `exists` if something is there.
    pub(super) async fn put<W: Wire>(&mut self, wire: &W, exists: bool) -> Result<(), RemoteError> {
        if wire.replace(&self.written, &self.target).await? {
            return Ok(());
        }
        if !exists {
            return wire.rename(&self.written, &self.target).await;
        }
        // The server cannot replace in one step: keep the old file until the new one is there.
        let folder = self.target.parent().unwrap_or_else(RemotePath::root);
        let aside = folder.join(&aside_name()).ok_or(RemoteError::NotFound)?;
        // Noted first, because the answer to the rename may never arrive.
        self.aside = Some(aside.clone());
        wire.rename(&self.target, &aside).await?;
        if let Err(error) = wire.rename(&self.written, &self.target).await {
            wire.rename(&aside, &self.target).await?;
            self.aside = None;
            return Err(error);
        }
        remove_old(wire, &aside).await;
        Ok(())
    }

    /// Looks at what is there now. Returns the target if the copy has arrived after all;
    /// otherwise the old file is back in its place.
    pub(super) async fn settle<W: Wire>(&self, wire: &W) -> Result<Option<Stamp>, RemoteError> {
        let there = wire.stat(&self.target).await?.map(stamp_of);
        if there == Some(self.stamp) && wire.stat(&self.written).await?.is_none() {
            if let Some(aside) = &self.aside
                && wire.stat(aside).await?.is_some()
            {
                remove_old(wire, aside).await;
            }
            return Ok(there);
        }
        if there.is_none()
            && let Some(aside) = &self.aside
            && wire.stat(aside).await?.is_some()
        {
            wire.rename(aside, &self.target).await?;
        }
        Ok(None)
    }
}

async fn remove_old<W: Wire>(wire: &W, aside: &RemotePath) {
    if let Err(error) = wire.remove_file(aside).await {
        tracing::warn!(%error, path = aside.as_str(), "old copy left behind");
    }
}

//! The temporary file of an upload that replaces something. It gets the owner and the rights
//! of the old file while it is still empty, so that the content is never open to others.

use tokio::io::AsyncWriteExt as _;

use crate::{
    DirectWrite, RemoteError,
    wire::{Node, Wire},
};

/// Added while the copy is being written; the exact rights of the old file follow at the end.
const OWNER_WRITE: u32 = 0o200;

/// Creates the file without content.
pub(super) async fn create<W: Wire>(
    wire: &W,
    part: &sluice_core::RemotePath,
) -> Result<(), RemoteError> {
    let mut empty = wire.writer(part, 0).await?;
    let closed = empty.shutdown().await;
    closed.map_err(|error| RemoteError::Protocol(error.to_string()))
}

/// Gives the empty file what `old` had. Fails where it would stay open to more people than
/// the old file, or where nobody can tell.
pub(super) async fn take_over<W: Wire>(
    wire: &W,
    part: &sluice_core::RemotePath,
    old: Node,
) -> Result<(), RemoteError> {
    // The owner goes first, because changing it clears some of the rights.
    if let Some(owner) = old.owner
        && wire.peek(part).await?.and_then(|node| node.owner) != Some(owner)
        && let Err(error) = wire.set_owner(part, owner).await
    {
        // Only root may give files away, so this is the normal case.
        tracing::warn!(%error, "the owner was not kept");
    }
    let Some(mode) = old.permissions else {
        return Ok(());
    };
    let mode = mode | OWNER_WRITE;
    let refused = wire.set_attributes(part, None, Some(mode)).await.err();
    // Some servers leave names with a dot out of listings, but still answer about them.
    let got = match wire.peek(part).await? {
        Some(node) => node.permissions,
        None => wire.stat(part).await?.and_then(|node| node.permissions),
    };
    let too_open = match got {
        Some(got) => got & !mode != 0,
        None => refused.is_some(),
    };
    if too_open {
        return Err(RemoteError::NeedsDirectWrite(DirectWrite::Permissions));
    }
    if let Some(error) = refused {
        tracing::warn!(%error, "permissions were not set");
    }
    Ok(())
}

//! Moving the bytes, telling the two ends of a failure apart.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::Control;

/// Written per step. Network reads arrive in smaller pieces, and writing each of them to the
/// disk on its own costs speed.
const CHUNK: usize = 1024 * 1024;

/// Which end failed.
pub(super) enum CopyError {
    Source(io::Error),
    Target(io::Error),
}

/// Copies everything and completes the target.
pub(super) async fn copy(
    from: &mut (impl AsyncRead + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
    control: &Control,
) -> Result<(), CopyError> {
    let mut buffer = vec![0; CHUNK];
    loop {
        let filled = fill(from, &mut buffer).await.map_err(CopyError::Source)?;
        if filled == 0 {
            break;
        }
        to.write_all(&buffer[..filled])
            .await
            .map_err(CopyError::Target)?;
        control.advance(filled);
    }
    // Only this confirms that everything arrived.
    to.shutdown().await.map_err(CopyError::Target)
}

/// Reads until the buffer is full or the source ends.
async fn fill(from: &mut (impl AsyncRead + Unpin), buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        let read = from.read(&mut buffer[filled..]).await?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    Ok(filled)
}

//! Moving the bytes, telling the two ends of a failure apart.

use std::io;

use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::{Duration, Instant},
};

use super::Control;

/// Written per step. Network reads arrive in smaller pieces, and writing each of them to the
/// disk on its own costs speed.
const CHUNK: usize = 1024 * 1024;
/// A slow source is not waited for longer than this, so that the progress and the speed keep
/// moving.
const PATIENCE: Duration = Duration::from_millis(500);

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
        send(&buffer[..filled], to, control)
            .await
            .map_err(CopyError::Target)?;
    }
    // Only this confirms that everything arrived.
    to.shutdown().await.map_err(CopyError::Target)
}

/// Writes everything, counting each part the target takes.
async fn send(
    mut chunk: &[u8],
    to: &mut (impl AsyncWrite + Unpin),
    control: &Control,
) -> io::Result<()> {
    while !chunk.is_empty() {
        let taken = to.write(chunk).await?;
        if taken == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        control.advance(taken);
        chunk = &chunk[taken..];
    }
    Ok(())
}

/// Reads until the buffer is full, the source ends or it takes too long.
async fn fill(from: &mut (impl AsyncRead + Unpin), buffer: &mut [u8]) -> io::Result<usize> {
    let since = Instant::now();
    let mut filled = 0;
    while filled < buffer.len() && (filled == 0 || since.elapsed() < PATIENCE) {
        let read = from.read(&mut buffer[filled..]).await?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    Ok(filled)
}

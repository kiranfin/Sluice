//! An open file of the server in memory, which can break off in the middle.

use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use super::{Memory, State};

/// One open file.
pub(super) struct Stream {
    pub(super) server: Memory,
    pub(super) generation: usize,
    pub(super) path: String,
    pub(super) position: usize,
}

/// Bytes per step, so that faults strike in the middle of a file.
const STEP: usize = 64 * 1024;

impl Stream {
    /// How much of `wanted` still travels before the connection drops or the user cancels.
    fn travel(state: &mut State, generation: usize, wanted: usize) -> io::Result<usize> {
        if state.generation != generation {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let wanted = wanted.min(STEP);
        if let Some(left) = state.cut_after {
            if left == 0 {
                state.cut_after = None;
                state.drop_connections();
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            state.cut_after = Some(left.saturating_sub(wanted));
        }
        if let Some((left, control)) = state.cancel_after.take() {
            if left <= wanted {
                control.cancel();
            } else {
                state.cancel_after = Some((left - wanted, control));
            }
        }
        state.moved += wanted;
        Ok(wanted)
    }
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let mut state = self.server.state();
        let length = state.items[&self.path].data.len();
        let wanted = buffer.remaining().min(length - self.position.min(length));
        if wanted == 0 {
            return Poll::Ready(Ok(()));
        }
        let count = Self::travel(&mut state, self.generation, wanted)?;
        let data = &state.items[&self.path].data;
        buffer.put_slice(&data[self.position..self.position + count]);
        drop(state);
        self.position += count;
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let mut state = self.server.state();
        let count = Self::travel(&mut state, self.generation, bytes.len())?;
        let position = self.position;
        let Some(file) = state.items.get_mut(&self.path) else {
            return Poll::Ready(Err(io::ErrorKind::NotFound.into()));
        };
        file.data.resize(file.data.len().max(position + count), 0);
        file.data[position..position + count].copy_from_slice(&bytes[..count]);
        let mode = file.node.permissions;
        if !state.written_under.contains(&mode) {
            state.written_under.push(mode);
        }
        drop(state);
        self.position += count;
        Poll::Ready(Ok(count))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

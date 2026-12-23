//! The content of a file on its own data connection. Only the server's closing reply says
//! that it arrived whole, so it is part of the stream.

use std::{
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use suppaftp::{FtpResult, tokio::AsyncRustlsStream, tokio::TransferStream};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    time::{Instant, Sleep},
};

use super::line::{Line, breaks};

/// How long nothing may move before the connection counts as lost.
const STALL_TIMEOUT: Duration = Duration::from_secs(60);

type Ending = Pin<Box<dyn Future<Output = FtpResult<()>> + Send>>;

enum Stage {
    Moving(Box<TransferStream<AsyncRustlsStream>>),
    /// Waiting for the closing reply.
    Ending(Ending),
    Done,
}

/// A transfer under way. Dropped before it is done, the control connection is given up,
/// because nobody knows what the server still has to say about it.
pub(super) struct Transfer {
    stage: Stage,
    line: Arc<Line>,
    stall: Pin<Box<Sleep>>,
}

impl Transfer {
    pub(super) fn new(stream: TransferStream<AsyncRustlsStream>, line: Arc<Line>) -> Self {
        line.set_busy(true);
        Self {
            stage: Stage::Moving(Box::new(stream)),
            line,
            stall: Box::pin(tokio::time::sleep(STALL_TIMEOUT)),
        }
    }

    /// Passes a step of the data connection on, unless nothing has moved for too long.
    fn watch<T>(&mut self, step: Poll<io::Result<T>>, cx: &mut Context<'_>) -> Poll<io::Result<T>> {
        match step {
            Poll::Ready(done) => {
                self.stall.as_mut().reset(Instant::now() + STALL_TIMEOUT);
                Poll::Ready(done)
            }
            Poll::Pending => match self.stall.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(Err(io::ErrorKind::TimedOut.into())),
                Poll::Pending => Poll::Pending,
            },
        }
    }

    /// Closes the data connection and reads what the server says about the transfer.
    fn poll_end(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.stage = match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Moving(stream) => Stage::Ending(Box::pin(stream.finish())),
            other => other,
        };
        let Stage::Ending(ending) = &mut self.stage else {
            return Poll::Ready(Ok(()));
        };
        let step = ending.as_mut().poll(cx).map(|reply| {
            if reply.as_ref().is_err_and(breaks) {
                self.line.give_up();
            }
            reply.map_err(io::Error::other)
        });
        if step.is_ready() {
            self.stage = Stage::Done;
            self.line.set_busy(false);
        }
        self.watch(step, cx)
    }
}

impl AsyncRead for Transfer {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let Stage::Moving(stream) = &mut this.stage else {
            return this.poll_end(cx);
        };
        let before = buf.filled().len();
        let room = buf.remaining() > 0;
        match Pin::new(stream.as_mut()).poll_read(cx, buf) {
            Poll::Ready(Ok(())) if room && buf.filled().len() == before => this.poll_end(cx),
            // Some servers close without saying goodbye in TLS. The size and the closing
            // reply still show whether something is missing.
            Poll::Ready(Err(error)) if error.kind() == io::ErrorKind::UnexpectedEof => {
                this.poll_end(cx)
            }
            step => this.watch(step, cx),
        }
    }
}

impl AsyncWrite for Transfer {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let Stage::Moving(stream) = &mut this.stage else {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        };
        let step = Pin::new(stream.as_mut()).poll_write(cx, data);
        this.watch(step, cx)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let Stage::Moving(stream) = &mut this.stage else {
            return Poll::Ready(Ok(()));
        };
        let step = Pin::new(stream.as_mut()).poll_flush(cx);
        this.watch(step, cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().poll_end(cx)
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        if !matches!(self.stage, Stage::Done) {
            self.line.give_up();
            self.line.set_busy(false);
        }
    }
}

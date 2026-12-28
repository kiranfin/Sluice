//! The connection below SSH, which can be watched while russh waits for the user.
//!
//! russh reads nothing during that time, so it would not notice a server that hangs up.

use std::{
    future::poll_fn,
    io,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::{Context, Poll, ready},
};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::Stream;

/// Before it has let us in, a server has no business sending this much unasked.
const MOST_EARLY: usize = 64 * 1024;

struct Inner {
    stream: Box<dyn Stream>,
    /// Arrived while watching, and still to be read by SSH.
    early: Vec<u8>,
}

/// The stream SSH runs on.
pub(super) struct Socket(Arc<Mutex<Inner>>);

/// A second look at the same stream.
pub(super) struct Watch(Arc<Mutex<Inner>>);

impl Socket {
    pub(super) fn new(stream: Box<dyn Stream>) -> (Self, Watch) {
        let inner = Arc::new(Mutex::new(Inner {
            stream,
            early: Vec::new(),
        }));
        (Self(Arc::clone(&inner)), Watch(inner))
    }
}

/// Nothing is left half done by a thread that held it.
fn lock(inner: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Watch {
    /// Resolves once the server has closed the connection. What arrives until then is kept
    /// for SSH. Only for times at which SSH itself does not read.
    pub(super) async fn hung_up(&self) {
        poll_fn(|context| {
            let mut inner = lock(&self.0);
            while inner.early.len() < MOST_EARLY {
                let mut chunk = [0; 1024];
                let mut read = ReadBuf::new(&mut chunk);
                let outcome = ready!(Pin::new(&mut inner.stream).poll_read(context, &mut read));
                if outcome.is_err() || read.filled().is_empty() {
                    break;
                }
                inner.early.extend_from_slice(read.filled());
            }
            Poll::Ready(())
        })
        .await;
    }
}

impl AsyncRead for Socket {
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        out: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let mut inner = lock(&self.0);
        if inner.early.is_empty() {
            return Pin::new(&mut inner.stream).poll_read(context, out);
        }
        let count = inner.early.len().min(out.remaining());
        out.put_slice(&inner.early[..count]);
        inner.early.drain(..count);
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Socket {
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut lock(&self.0).stream).poll_write(context, data)
    }

    fn poll_flush(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut lock(&self.0).stream).poll_flush(context)
    }

    fn poll_shutdown(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut lock(&self.0).stream).poll_shutdown(context)
    }
}

#[cfg(test)]
mod tests {
    use tokio::{
        io::{AsyncReadExt as _, AsyncWriteExt as _},
        net::{TcpListener, TcpStream},
    };

    use super::*;

    #[tokio::test]
    async fn a_hang_up_is_seen_and_what_came_before_is_kept() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("its address");
        let tcp = TcpStream::connect(address).await.expect("connect");
        let (mut server, _) = listener.accept().await.expect("accept");
        let (mut socket, watch) = Socket::new(Box::new(tcp));

        server.write_all(b"bye").await.expect("send");
        drop(server);
        watch.hung_up().await;

        let mut kept = Vec::new();
        socket.read_to_end(&mut kept).await.expect("read");
        assert_eq!(kept, b"bye");
    }
}

//! Going through a jump host: a channel of its SSH connection carries the connection to the
//! server behind it.

use std::{
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use russh::client::Msg;
use russh::{ChannelOpenFailure, ChannelStream};
use sluice_core::HostKey;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use super::{CONNECT_TIMEOUT, Connection, Line, protocol};
use crate::{Gate, Passage, Pending, RemoteError, Stream, Target};

/// A channel that keeps the connection it belongs to open as long as it lives.
struct Tunnel {
    channel: ChannelStream<Msg>,
    _carrier: Arc<Connection>,
}

impl Connection {
    /// A stream from this server to `host` and `port`.
    async fn forward(
        self: Arc<Self>,
        host: String,
        port: u16,
    ) -> Result<Box<dyn Stream>, RemoteError> {
        // Where the connection comes from is of no interest to the other end.
        let opening = self
            .handle
            .channel_open_direct_tcpip(host, port.into(), "127.0.0.1", 0);
        let opened = tokio::time::timeout(CONNECT_TIMEOUT, opening)
            .await
            .map_err(|_| RemoteError::JumpUnreachable)?;
        let channel = opened.map_err(|error| match error {
            russh::Error::ChannelOpenFailure(reason) => refusal(&reason),
            _ if self.is_closed() => RemoteError::Disconnected,
            other => protocol(other),
        })?;
        Ok(Box::new(Tunnel {
            channel: channel.into_stream(),
            _carrier: self,
        }))
    }
}

/// Why the jump host opened no channel.
fn refusal(reason: &ChannelOpenFailure) -> RemoteError {
    match reason {
        ChannelOpenFailure::AdministrativelyProhibited | ChannelOpenFailure::UnknownChannelType => {
            RemoteError::NoForwarding
        }
        ChannelOpenFailure::ResourceShortage => RemoteError::NoChannel,
        _ => RemoteError::JumpUnreachable,
    }
}

impl Passage for Arc<Line> {
    fn account(&self) -> (&Target, &HostKey) {
        Line::account(self)
    }

    fn is_lost(&self) -> bool {
        Line::is_lost(self)
    }

    fn open(&self, host: String, port: u16) -> Pending<Box<dyn Stream>> {
        let line = Arc::clone(self);
        Box::pin(async move { line.connection().await?.forward(host, port).await })
    }
}

impl Line {
    /// The way through the server of this line, on one connection for all that is behind it.
    pub(crate) fn into_gate(self, first: Arc<Connection>) -> Gate {
        Gate::new(Arc::new(self.sharing(first)))
    }
}

impl AsyncRead for Tunnel {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        out: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.channel).poll_read(context, out)
    }
}

impl AsyncWrite for Tunnel {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.channel).poll_write(context, data)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.channel).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.channel).poll_shutdown(context)
    }
}

#[cfg(test)]
mod tests;

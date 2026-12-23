//! The login shell of an account in a pseudo terminal.

use russh::client::Msg;
use russh::{Channel, ChannelMsg, ChannelReadHalf, ChannelWriteHalf};
use sluice_core::TerminalSize;
use tokio::sync::mpsc;

use super::{Connection, protocol};
use crate::{RemoteError, Shell, ShellPeer, ShellRequest};

/// What programs on the server take the terminal for.
const TERM: &str = "xterm-256color";

impl Connection {
    /// Starts the login shell in a pseudo terminal of the given size. The connection
    /// belongs to the shell from now on. Has to run inside a runtime.
    ///
    /// The locale is left as the server sets it.
    ///
    /// # Errors
    ///
    /// Returns [`RemoteError::NoShell`] if the server refuses the terminal or the shell.
    pub async fn shell(self, size: TerminalSize) -> Result<Shell, RemoteError> {
        let mut channel = self.handle.channel_open_session().await.map_err(protocol)?;
        channel
            .request_pty(
                false,
                TERM,
                size.columns.into(),
                size.rows.into(),
                0,
                0,
                &[],
            )
            .await
            .map_err(protocol)?;
        channel.request_shell(true).await.map_err(protocol)?;
        let early = accepted(&mut channel).await?;
        let (shell, peer) = Shell::pair();
        if !early.is_empty() {
            // The channel is new and empty, so there is room.
            let _ = peer.output.try_send(early);
        }
        tokio::spawn(run(self, channel, peer));
        Ok(shell)
    }
}

/// Waits for the answer to the request for a shell and returns what arrived before it.
async fn accepted(channel: &mut Channel<Msg>) -> Result<Vec<u8>, RemoteError> {
    let mut early = Vec::new();
    loop {
        match channel.wait().await {
            Some(ChannelMsg::Success) => return Ok(early),
            Some(ChannelMsg::Data { data }) => early.extend_from_slice(&data),
            Some(ChannelMsg::Failure) | None => return Err(RemoteError::NoShell),
            Some(_) => {}
        }
    }
}

/// Carries both directions until the shell ends or its user lets go of it.
async fn run(connection: Connection, channel: Channel<Msg>, peer: ShellPeer) {
    let (mut read, write) = channel.split();
    // Both at once, so that a full line in one direction never stops the other.
    tokio::select! {
        () = forward(&mut read, peer.output) => {}
        () = obey(&write, peer.requests) => {}
    }
    // A failing goodbye changes nothing.
    let _ = write.close().await;
    drop(connection);
}

/// Passes on what the shell writes.
async fn forward(read: &mut ChannelReadHalf, output: mpsc::Sender<Vec<u8>>) {
    while let Some(message) = read.wait().await {
        match message {
            ChannelMsg::Data { data } | ChannelMsg::ExtendedData { data, .. } => {
                if output.send(data.to_vec()).await.is_err() {
                    break;
                }
            }
            ChannelMsg::Eof | ChannelMsg::Close => break,
            _ => {}
        }
    }
}

/// Carries out what the user sends.
async fn obey(write: &ChannelWriteHalf<Msg>, mut requests: mpsc::UnboundedReceiver<ShellRequest>) {
    while let Some(request) = requests.recv().await {
        let sent = match request {
            ShellRequest::Data(data) => write.data_bytes(data).await,
            ShellRequest::Resize(size) => {
                let (columns, rows) = (size.columns.into(), size.rows.into());
                write.window_change(columns, rows, 0, 0).await
            }
        };
        if let Err(error) = sent {
            tracing::warn!(%error, "the shell takes no more input");
            break;
        }
    }
}

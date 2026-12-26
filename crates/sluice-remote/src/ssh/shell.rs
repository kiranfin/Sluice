//! The login shell of an account in a pseudo terminal, in the home folder or another one.

use std::sync::Arc;

use russh::client::Msg;
use russh::{Channel, ChannelMsg, ChannelReadHalf, ChannelWriteHalf};
use sluice_core::{RemotePath, TerminalSize, shell_quote};
use tokio::sync::mpsc;

use super::{Connection, protocol};
use crate::{RemoteError, Shell, ShellPeer, ShellRequest};

/// What programs on the server take the terminal for.
const TERM: &str = "xterm-256color";

/// Goes to the folder it is given and then becomes the login shell. `sh` runs it, because a
/// failing `cd` ends a command line of csh, and the shell shall open even then.
const ENTER: &str = r#"cd -- "$1"; exec "${SHELL:-/bin/sh}" -l"#;

impl Connection {
    /// Starts the login shell in a pseudo terminal of the given size, in `folder` if one is
    /// given. The shell keeps the connection open as long as it runs. Has to run inside a
    /// runtime.
    ///
    /// The locale is left as the server sets it.
    ///
    /// # Errors
    ///
    /// Returns [`RemoteError::NoShell`] if the server refuses the terminal or the shell.
    pub async fn shell(
        self: Arc<Self>,
        size: TerminalSize,
        folder: Option<&RemotePath>,
    ) -> Result<Shell, RemoteError> {
        let mut channel = self.channel().await?;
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
        let (early, outside) = start(&mut channel, folder).await?;
        let (mut shell, peer) = Shell::pair();
        shell.outside_folder = outside;
        if !early.is_empty() {
            // The channel is new and empty, so there is room.
            let _ = peer.output.try_send(early);
        }
        tokio::spawn(run(self, channel, peer));
        Ok(shell)
    }
}

/// Starts the shell, in `folder` where that works and in the home folder otherwise. Returns
/// what it wrote already, and whether it is outside the folder that was asked for.
async fn start(
    channel: &mut Channel<Msg>,
    folder: Option<&RemotePath>,
) -> Result<(Vec<u8>, bool), RemoteError> {
    if let Some(command) = folder.and_then(enter)
        && let Some(early) = start_in(channel, command).await?
    {
        return Ok((early, false));
    }
    channel.request_shell(true).await.map_err(protocol)?;
    Ok((accepted(channel).await?, folder.is_some()))
}

/// The command for a shell in `folder`, if its name can be written safely.
fn enter(folder: &RemotePath) -> Option<String> {
    let word = shell_quote(folder.as_str())?;
    Some(format!("exec sh -c '{ENTER}' sh {word}"))
}

/// Runs `command` in place of the login shell. `None` if the server refuses it.
async fn start_in(
    channel: &mut Channel<Msg>,
    command: String,
) -> Result<Option<Vec<u8>>, RemoteError> {
    channel.exec(true, command).await.map_err(protocol)?;
    match accepted(channel).await {
        Ok(early) => Ok(Some(early)),
        Err(RemoteError::NoShell) => Ok(None),
        Err(error) => Err(error),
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
async fn run(connection: Arc<Connection>, channel: Channel<Msg>, peer: ShellPeer) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_one_word_of_the_command() {
        let command = enter(&RemotePath::parse("/srv/it's here"));

        assert_eq!(
            command.as_deref(),
            Some(r#"exec sh -c 'cd -- "$1"; exec "${SHELL:-/bin/sh}" -l' sh '/srv/it'\''s here'"#)
        );
        assert_eq!(enter(&RemotePath::parse("/srv/a\nb")), None);
    }
}

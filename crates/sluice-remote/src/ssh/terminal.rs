//! The output side of a command running in a pseudo terminal.

use russh::client::{Handle, Msg};
use russh::{Channel, ChannelMsg};

use super::host_key::HostKeyCheck;

/// A command in a pseudo terminal.
pub struct Terminal {
    channel: Channel<Msg>,
}

impl Terminal {
    pub(super) async fn run(
        handle: &Handle<HostKeyCheck>,
        command: &str,
        columns: u16,
        rows: u16,
    ) -> Result<Self, russh::Error> {
        let channel = handle.channel_open_session().await?;
        channel
            .request_pty(
                false,
                "xterm-256color",
                columns.into(),
                rows.into(),
                0,
                0,
                &[],
            )
            .await?;
        channel.set_env(false, "LANG", "en_US.UTF-8").await?;
        channel.exec(true, command).await?;
        Ok(Self { channel })
    }

    /// The next chunk of terminal output, or `None` once the command has ended.
    pub async fn next_output(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.channel.wait().await? {
                ChannelMsg::Data { data } | ChannelMsg::ExtendedData { data, .. } => {
                    return Some(data.to_vec());
                }
                ChannelMsg::Eof | ChannelMsg::Close => return None,
                _ => {}
            }
        }
    }
}

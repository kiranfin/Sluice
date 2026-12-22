//! SSH connections with strict host key checking.

mod auth;
mod host_key;
mod terminal;

use std::{sync::Arc, time::Duration};

use russh::Disconnect;
use russh::client::{self, Handle};
use russh_sftp::client::SftpSession;
use sluice_core::HostKey;

pub use auth::Credential;
pub use terminal::Terminal;

use crate::RemoteError;
use host_key::{HostKeyCheck, Seen};

/// Where to connect and as whom.
#[derive(Debug, Clone)]
pub struct Target {
    /// Host name or IP address.
    pub host: String,
    /// TCP port.
    pub port: u16,
    /// Login name.
    pub user: String,
}

/// Data the server may send before it has to wait for us. The default of 2 MiB made
/// downloads noticeably slower than OpenSSH.
const WINDOW_SIZE: u32 = 16 * 1024 * 1024;
/// Largest SSH packet we accept.
const PACKET_SIZE: u32 = 65_535;
/// How long reaching the server may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
/// Keeps idle connections open through routers that forget quiet ones.
const KEEPALIVE: Duration = Duration::from_secs(30);

fn config() -> Arc<client::Config> {
    Arc::new(client::Config {
        nodelay: true,
        window_size: WINDOW_SIZE,
        maximum_packet_size: PACKET_SIZE,
        keepalive_interval: Some(KEEPALIVE),
        ..client::Config::default()
    })
}

/// Connects and exchanges keys; `seen` afterwards holds the key the server presented.
async fn handshake(
    host: &str,
    port: u16,
    expected: Option<&HostKey>,
    seen: &Seen,
) -> Result<Handle<HostKeyCheck>, RemoteError> {
    let check = HostKeyCheck::new(expected, seen);
    let connecting = client::connect(config(), (host, port), check);
    let outcome = tokio::time::timeout(CONNECT_TIMEOUT, connecting)
        .await
        .map_err(|_| RemoteError::Unreachable("timed out".into()))?;
    outcome.map_err(|error| match (expected, seen.get()) {
        (Some(expected), Some(actual)) if expected.fingerprint != actual.fingerprint => {
            RemoteError::HostKeyChanged {
                expected: expected.fingerprint.clone(),
                actual: actual.fingerprint.clone(),
            }
        }
        _ => RemoteError::Unreachable(error.to_string()),
    })
}

/// Reads the server's host key without logging in.
///
/// # Errors
///
/// Fails if the server cannot be reached or does not speak SSH.
pub async fn probe_host_key(host: &str, port: u16) -> Result<HostKey, RemoteError> {
    let seen = Seen::default();
    let handle = handshake(host, port, None, &seen).await?;
    // The key is already known here; a failing goodbye changes nothing.
    let _ = handle.disconnect(Disconnect::ByApplication, "", "en").await;
    seen.get().cloned().ok_or(RemoteError::NoHostKey)
}

/// An authenticated SSH connection.
pub struct Connection {
    handle: Handle<HostKeyCheck>,
}

impl Connection {
    /// Connects, checks the host key against `trusted` and only then logs in.
    ///
    /// # Errors
    ///
    /// Returns [`RemoteError::HostKeyChanged`] before any credential leaves this machine if
    /// the server presents another key.
    pub async fn open(
        target: &Target,
        trusted: &HostKey,
        credential: &Credential,
    ) -> Result<Self, RemoteError> {
        let seen = Seen::default();
        let mut handle = handshake(&target.host, target.port, Some(trusted), &seen).await?;
        auth::authenticate(&mut handle, &target.user, credential).await?;
        Ok(Self { handle })
    }

    /// Whether the connection has ended.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.handle.is_closed()
    }

    /// Opens an SFTP session on its own channel.
    ///
    /// # Errors
    ///
    /// Fails if the server offers no SFTP subsystem.
    pub async fn sftp(&self) -> Result<SftpSession, RemoteError> {
        let channel = self.handle.channel_open_session().await.map_err(protocol)?;
        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(protocol)?;
        SftpSession::new(channel.into_stream())
            .await
            .map_err(|error| RemoteError::Protocol(error.to_string()))
    }

    /// Runs `command` in a pseudo terminal of the given size.
    ///
    /// # Errors
    ///
    /// Fails if the server refuses the terminal or the command.
    pub async fn run_in_terminal(
        &self,
        command: &str,
        columns: u16,
        rows: u16,
    ) -> Result<Terminal, RemoteError> {
        Terminal::run(&self.handle, command, columns, rows)
            .await
            .map_err(protocol)
    }
}

fn protocol(error: impl std::fmt::Display) -> RemoteError {
    RemoteError::Protocol(error.to_string())
}

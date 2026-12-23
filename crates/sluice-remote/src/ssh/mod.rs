//! SSH connections with strict host key checking.

mod auth;
mod host_key;
mod shell;

use std::{sync::Arc, time::Duration};

use russh::client::{self, Handle};
use russh::keys::Algorithm;
use russh::{Disconnect, Preferred};
use russh_sftp::client::SftpSession;
use sluice_core::HostKey;

pub use auth::Credential;

use crate::{RemoteError, Target};
use host_key::{HostKeyCheck, Seen};

/// Data the server may send before it has to wait for us. The default of 2 MiB made
/// downloads noticeably slower than OpenSSH.
const WINDOW_SIZE: u32 = 16 * 1024 * 1024;
/// Largest SSH packet we accept.
const PACKET_SIZE: u32 = 65_535;
/// How long reaching the server may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
/// Keeps idle connections open through routers that forget quiet ones.
const KEEPALIVE: Duration = Duration::from_secs(30);

/// The default order of host key types, with the kind that is already known first. Without
/// that, a server with a further kind of key would look like a changed one.
fn preferred(known: Option<&HostKey>) -> Preferred {
    let mut preferred = Preferred::DEFAULT;
    let Some(known) = known.and_then(|key| Algorithm::new(&key.algorithm).ok()) else {
        return preferred;
    };
    // An RSA key signs with several algorithms.
    let same = |other: &Algorithm| {
        if matches!(known, Algorithm::Rsa { .. }) {
            matches!(other, Algorithm::Rsa { .. })
        } else {
            *other == known
        }
    };
    let (mut first, rest): (Vec<_>, Vec<_>) = preferred.key.iter().cloned().partition(same);
    first.extend(rest);
    preferred.key = first.into();
    preferred
}

fn config(known: Option<&HostKey>) -> Arc<client::Config> {
    Arc::new(client::Config {
        preferred: preferred(known),
        nodelay: true,
        window_size: WINDOW_SIZE,
        maximum_packet_size: PACKET_SIZE,
        keepalive_interval: Some(KEEPALIVE),
        ..client::Config::default()
    })
}

/// Connects and exchanges keys; `seen` afterwards holds the key the server presented.
/// A key of the kind of `known` is asked for first; only `expected` is let in, if given.
async fn handshake(
    (host, port): (&str, u16),
    known: Option<&HostKey>,
    expected: Option<&HostKey>,
    seen: &Seen,
) -> Result<Handle<HostKeyCheck>, RemoteError> {
    let check = HostKeyCheck::new(expected, seen);
    let connecting = client::connect(config(known), (host, port), check);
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

/// Reads the server's host key without logging in. Where the server has several, the kind
/// of `known` is asked for.
///
/// # Errors
///
/// Fails if the server cannot be reached or does not speak SSH.
pub async fn probe_host_key(
    host: &str,
    port: u16,
    known: Option<&HostKey>,
) -> Result<HostKey, RemoteError> {
    let seen = Seen::default();
    let handle = handshake((host, port), known, None, &seen).await?;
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
        let server = (target.host.as_str(), target.port);
        let mut handle = handshake(server, Some(trusted), Some(trusted), &seen).await?;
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
}

fn protocol(error: impl std::fmt::Display) -> RemoteError {
    RemoteError::Protocol(error.to_string())
}

#[cfg(test)]
mod tests {
    use russh::keys::{EcdsaCurve, HashAlg};

    use super::*;

    fn first(algorithm: &str) -> Vec<Algorithm> {
        let known = HostKey {
            algorithm: algorithm.into(),
            fingerprint: String::new(),
        };
        preferred(Some(&known)).key.into_owned()
    }

    #[test]
    fn the_known_kind_of_key_is_asked_for_first() {
        let curve = EcdsaCurve::NistP384;
        assert_eq!(first("ecdsa-sha2-nistp384")[0], Algorithm::Ecdsa { curve });
        let rsa = |hash| Algorithm::Rsa { hash };
        let all = [
            rsa(Some(HashAlg::Sha512)),
            rsa(Some(HashAlg::Sha256)),
            rsa(None),
        ];
        assert_eq!(first("ssh-rsa")[..3], all);
        assert_eq!(first("ssh-rsa").len(), Preferred::DEFAULT.key.len());
    }

    #[test]
    fn without_a_known_key_the_order_stays() {
        assert_eq!(preferred(None).key, Preferred::DEFAULT.key);
    }
}

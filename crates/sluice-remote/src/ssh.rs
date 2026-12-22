//! SSH connections with strict host key checking.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use russh::client::{self, Handle, Msg};
use russh::keys::{HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate, load_secret_key};
use russh::{Channel, ChannelMsg, Disconnect};
use russh_sftp::client::SftpSession;
use secrecy::{ExposeSecret, SecretString};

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

/// How to prove who we are.
#[derive(Debug)]
pub enum Credential {
    /// A password.
    Password(SecretString),
    /// A private key file, optionally protected by a passphrase.
    KeyFile {
        /// Path of the key file. The key stays there, it is never copied.
        path: PathBuf,
        /// Passphrase of the key, if it has one.
        passphrase: Option<SecretString>,
    },
}

/// Why an SSH operation failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The connection or the protocol failed.
    #[error("SSH connection failed: {0}")]
    Ssh(#[from] russh::Error),
    /// The server's key differs from the expected one. Nothing secret was sent.
    #[error("host key mismatch: expected {expected}, got {actual}")]
    HostKeyMismatch {
        /// Fingerprint that was trusted before.
        expected: String,
        /// Fingerprint the server presented now.
        actual: String,
    },
    /// The server presented no host key.
    #[error("the server sent no host key")]
    NoHostKey,
    /// The server rejected the login.
    #[error("the server rejected the login")]
    AuthRejected,
    /// The key file could not be read or decrypted.
    #[error("key file could not be loaded: {0}")]
    Key(#[from] russh::keys::Error),
    /// The SFTP subsystem failed.
    #[error("SFTP failed: {0}")]
    Sftp(#[from] russh_sftp::client::error::Error),
}

/// Records the presented host key and accepts it only if it matches.
struct HostKeyCheck {
    expected: Option<String>,
    seen: Arc<OnceLock<String>>,
}

impl client::Handler for HostKeyCheck {
    type Error = russh::Error;

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn check_server_key(
        &mut self,
        key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let actual = key.public_key().fingerprint(HashAlg::Sha256).to_string();
        let trusted = self
            .expected
            .as_ref()
            .is_none_or(|expected| *expected == actual);
        // Only the first key exchange decides which fingerprint is reported.
        let _ = self.seen.set(actual);
        Ok(trusted)
    }
}

/// Data the server may send before it has to wait for us. The default of 2 MiB made
/// downloads noticeably slower than OpenSSH.
const WINDOW_SIZE: u32 = 16 * 1024 * 1024;
/// Largest SSH packet we accept.
const PACKET_SIZE: u32 = 65_535;

fn config() -> Arc<client::Config> {
    Arc::new(client::Config {
        nodelay: true,
        window_size: WINDOW_SIZE,
        maximum_packet_size: PACKET_SIZE,
        ..client::Config::default()
    })
}

/// Reads the server's host key fingerprint without logging in.
///
/// # Errors
///
/// Fails if the server cannot be reached or does not speak SSH.
pub async fn probe_fingerprint(host: &str, port: u16) -> Result<String, Error> {
    let seen = Arc::new(OnceLock::new());
    let check = HostKeyCheck {
        expected: None,
        seen: Arc::clone(&seen),
    };
    let handle = client::connect(config(), (host, port), check).await?;
    handle
        .disconnect(Disconnect::ByApplication, "", "en")
        .await?;
    seen.get().cloned().ok_or(Error::NoHostKey)
}

/// An authenticated SSH connection.
pub struct Connection {
    handle: Handle<HostKeyCheck>,
}

impl Connection {
    /// Connects, checks the host key against `fingerprint` and only then logs in.
    ///
    /// # Errors
    ///
    /// Returns [`Error::HostKeyMismatch`] before any credential leaves this machine if the
    /// server presents another key, and [`Error::AuthRejected`] if the login fails.
    pub async fn open(
        target: &Target,
        fingerprint: &str,
        credential: &Credential,
    ) -> Result<Self, Error> {
        let seen = Arc::new(OnceLock::new());
        let check = HostKeyCheck {
            expected: Some(fingerprint.to_owned()),
            seen: Arc::clone(&seen),
        };
        let address = (target.host.as_str(), target.port);
        let mut handle = match client::connect(config(), address, check).await {
            Ok(handle) => handle,
            Err(error) => {
                return Err(match seen.get() {
                    Some(actual) if actual != fingerprint => Error::HostKeyMismatch {
                        expected: fingerprint.to_owned(),
                        actual: actual.clone(),
                    },
                    _ => error.into(),
                });
            }
        };
        authenticate(&mut handle, &target.user, credential).await?;
        Ok(Self { handle })
    }

    /// Opens an SFTP session on its own channel.
    ///
    /// # Errors
    ///
    /// Fails if the server offers no SFTP subsystem.
    pub async fn sftp(&self) -> Result<SftpSession, Error> {
        let channel = self.handle.channel_open_session().await?;
        channel.request_subsystem(true, "sftp").await?;
        Ok(SftpSession::new(channel.into_stream()).await?)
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
    ) -> Result<Terminal, Error> {
        let channel = self.handle.channel_open_session().await?;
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
        Ok(Terminal { channel })
    }
}

async fn authenticate(
    handle: &mut Handle<HostKeyCheck>,
    user: &str,
    credential: &Credential,
) -> Result<(), Error> {
    let result = match credential {
        Credential::Password(password) => {
            handle
                .authenticate_password(user, password.expose_secret())
                .await?
        }
        Credential::KeyFile { path, passphrase } => {
            let passphrase = passphrase.as_ref().map(ExposeSecret::expose_secret);
            let key = load_secret_key(path, passphrase)?;
            let hash = handle.best_supported_rsa_hash().await?.flatten();
            handle
                .authenticate_publickey(user, PrivateKeyWithHashAlg::new(Arc::new(key), hash))
                .await?
        }
    };
    if result.success() {
        Ok(())
    } else {
        Err(Error::AuthRejected)
    }
}

/// The output side of a command running in a pseudo terminal.
pub struct Terminal {
    channel: Channel<Msg>,
}

impl Terminal {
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

//! FTPS and FTP behind the [`Wire`](crate::wire::Wire) interface.
//!
//! FTPS is explicit (`AUTH TLS`) and limited to TLS 1.2, because servers want data
//! connections to resume the session, which TLS 1.3 does not allow reliably. It never falls
//! back to FTP.

mod ask;
mod line;
mod listing;
mod stream;
mod tls;
mod wire;

use std::time::Duration;

use secrecy::{ExposeSecret as _, SecretString};
use sluice_core::{HostKey, Protocol, RemotePath, TerminalSize};
use suppaftp::{FtpError, Mode, types::FileType};
use tokio::net::TcpStream;

use crate::{Execution, Identity, RemoteError, Shell, Target, wire::Dialer};
use ask::Abilities;
use line::{Ftp, Line, answer, explain};
pub(crate) use tls::Roots;
use tls::{Expect, Seen};
use wire::FtpWire;

/// How long reaching the server may take, encryption included.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);

/// How the connection is protected.
pub(crate) enum Security {
    /// Plain FTP.
    Plain,
    /// TLS to a server that proves to be this.
    Tls(Expect),
}

impl Security {
    /// What the trusted identity means for `protocol`. FTPS never becomes plain.
    pub(crate) fn of(protocol: Protocol, trusted: Identity) -> Result<Self, RemoteError> {
        match (protocol, trusted) {
            (Protocol::Ftp, Identity::Unprotected) => Ok(Self::Plain),
            (Protocol::Ftps, Identity::Certified) => Ok(Self::Tls(Expect::Certified)),
            (Protocol::Ftps, Identity::Key(key)) => Ok(Self::Tls(Expect::Pinned(key.fingerprint))),
            _ => Err(RemoteError::NoHostKey),
        }
    }
}

/// Connects and reads the greeting.
async fn greet(target: &Target) -> Result<Ftp, RemoteError> {
    let stream = TcpStream::connect((target.host.as_str(), target.port))
        .await
        .map_err(|error| RemoteError::Unreachable(error.to_string()))?;
    stream
        .set_nodelay(true)
        .map_err(|error| RemoteError::Unreachable(error.to_string()))?;
    let ftp = Ftp::connect_with_stream(stream).await;
    ftp.map_err(|error| RemoteError::Unreachable(error.to_string()))
}

/// Switches to TLS; `seen` afterwards holds the certificate the server presented.
async fn secure(
    ftp: Ftp,
    host: &str,
    expect: &Expect,
    roots: &Roots,
    seen: &Seen,
) -> Result<Ftp, RemoteError> {
    let connector = tls::connector(expect.clone(), roots, seen)?;
    ftp.into_secure(connector, host).await.map_err(|error| {
        if let (Expect::Pinned(expected), Some(shown)) = (expect, seen.get())
            && *expected != shown.fingerprint
        {
            return RemoteError::HostKeyChanged {
                expected: expected.clone(),
                actual: shown.fingerprint.clone(),
            };
        }
        match error {
            FtpError::UnexpectedResponse(_) => RemoteError::NoTls,
            other => explain(other),
        }
    })
}

/// Runs `work` unless the server takes too long.
async fn in_time<T>(work: impl Future<Output = Result<T, RemoteError>>) -> Result<T, RemoteError> {
    let done = tokio::time::timeout(CONNECT_TIMEOUT, work).await;
    done.map_err(|_| RemoteError::Unreachable("timed out".into()))?
}

/// Reads the certificate of an FTPS server without logging in.
pub(crate) async fn identify(target: &Target, roots: &Roots) -> Result<Identity, RemoteError> {
    let seen = Seen::default();
    let mut ftp = in_time(async {
        let ftp = greet(target).await?;
        secure(ftp, &target.host, &Expect::Anyone, roots, &seen).await
    })
    .await?;
    // The certificate is known here; a failing goodbye changes nothing.
    let _ = answer(ftp.quit()).await;
    let shown = seen.get().ok_or(RemoteError::NoHostKey)?;
    Ok(if shown.certified {
        Identity::Certified
    } else {
        Identity::Key(HostKey {
            algorithm: HostKey::CERTIFICATE.into(),
            fingerprint: shown.fingerprint.clone(),
        })
    })
}

/// Knows how to log in once more.
pub(crate) struct FtpDialer {
    target: Target,
    security: Security,
    password: SecretString,
    roots: Roots,
}

impl FtpDialer {
    pub(crate) fn new(
        target: Target,
        security: Security,
        password: SecretString,
        roots: Roots,
    ) -> Self {
        Self {
            target,
            security,
            password,
            roots,
        }
    }

    /// Connects, encrypts if asked to, and only then logs in.
    async fn log_in(&self) -> Result<Ftp, RemoteError> {
        let mut ftp = greet(&self.target).await?;
        if let Security::Tls(expect) = &self.security {
            let seen = Seen::default();
            ftp = secure(ftp, &self.target.host, expect, &self.roots, &seen).await?;
        }
        let login = ftp
            .login(self.target.user.as_str(), self.password.expose_secret())
            .await;
        login.map_err(explain)?;
        Ok(ftp)
    }

    async fn open(&self) -> Result<FtpWire, RemoteError> {
        let mut ftp = in_time(self.log_in()).await?;
        answer(ftp.transfer_type(FileType::Binary))
            .await
            .map_err(explain)?;
        // Data connections go to the address of the control connection, whatever the server
        // says: it must not send us elsewhere, and behind a router it would name the wrong one.
        ftp.set_passive_nat_workaround(true);
        let peer = ftp.get_ref().await.peer_addr();
        if peer.is_ok_and(|peer| peer.is_ipv6()) {
            ftp.set_mode(Mode::ExtendedPassive);
        }
        let abilities = Abilities::ask(&mut ftp).await?;
        let home = answer(ftp.pwd()).await.map_err(explain)?;
        Ok(FtpWire::new(
            Line::start(ftp),
            abilities,
            RemotePath::parse(&home),
        ))
    }
}

impl Dialer for FtpDialer {
    type Wire = FtpWire;

    async fn dial(&self) -> Result<FtpWire, RemoteError> {
        self.open().await
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn shell(&self, _: TerminalSize, _: Option<RemotePath>) -> Result<Shell, RemoteError> {
        Err(RemoteError::NoShell)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn execute(&self, _: String, _: Option<RemotePath>) -> Result<Execution, RemoteError> {
        Err(RemoteError::NoShell)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn follow(&self, _: RemotePath) -> Result<Execution, RemoteError> {
        Err(RemoteError::NoShell)
    }
}

#[cfg(test)]
mod tests;

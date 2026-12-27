//! The way to one account: a new login for every connection, or one connection that all
//! share.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use sluice_core::HostKey;
use tokio::sync::Mutex;

use super::{Connection, Credential};
use crate::{Gate, Questions, RemoteError, Target};

/// How the first login went decides how its connection is used.
enum Use {
    /// Every connection logs in anew.
    Fresh,
    /// An SSH agent may ask for a touch at every login, so one connection is shared. It is
    /// opened again when it is lost.
    Shared(Mutex<Arc<Connection>>),
    /// The login took an answer of the user, and another one would ask again. So this
    /// connection is shared, and once it is lost only the user can open the next.
    Held(Arc<Connection>),
}

/// Gets connections to one account, however its login went the first time.
pub(crate) struct Line {
    target: Target,
    trusted: HostKey,
    credential: Credential,
    connections: Use,
    /// The server refused a further login, so no other one is tried: several in a row can
    /// lock the account out.
    refused: AtomicBool,
}

impl Line {
    /// Logs in for the first time and returns that connection too.
    pub(crate) async fn open(
        target: Target,
        trusted: HostKey,
        credential: Credential,
        questions: &Questions,
    ) -> Result<(Self, Arc<Connection>), RemoteError> {
        let first = Connection::open_asking(&target, &trusted, &credential, questions).await?;
        let first = Arc::new(first);
        let connections = if first.was_asked() {
            Use::Held(Arc::clone(&first))
        } else if matches!(credential, Credential::Agent { .. }) {
            Use::Shared(Mutex::new(Arc::clone(&first)))
        } else {
            Use::Fresh
        };
        let line = Self {
            target,
            trusted,
            credential,
            connections,
            refused: AtomicBool::new(false),
        };
        Ok((line, first))
    }

    /// The same line on one connection for all, as what goes through a jump host needs it.
    pub(super) fn sharing(mut self, first: Arc<Connection>) -> Self {
        if matches!(self.connections, Use::Fresh) {
            self.connections = Use::Shared(Mutex::new(first));
        }
        self
    }

    /// The account and the key the server has to show.
    pub(super) fn account(&self) -> (&Target, &HostKey) {
        (&self.target, &self.trusted)
    }

    /// Whether the shared connection is gone, here or at a jump host on the way, so that only
    /// a new login replaces it.
    pub(crate) fn is_lost(&self) -> bool {
        let held = matches!(&self.connections, Use::Held(held) if held.is_closed());
        held || self.target.via.as_ref().is_some_and(Gate::is_lost)
    }

    /// Whether `other` goes to the same account of the same server.
    pub(crate) fn same_account(&self, other: &Self) -> bool {
        self.target == other.target && self.trusted == other.trusted
    }

    /// The shared connection, or a new one of its own.
    pub(crate) async fn connection(&self) -> Result<Arc<Connection>, RemoteError> {
        match &self.connections {
            Use::Fresh => self.log_in().await,
            Use::Shared(shared) => {
                // Held while logging in, so that all who wait get the same new one.
                let mut shared = shared.lock().await;
                if shared.is_closed() {
                    *shared = self.log_in().await?;
                }
                Ok(Arc::clone(&shared))
            }
            Use::Held(held) if held.is_closed() => Err(RemoteError::Disconnected),
            Use::Held(held) => Ok(Arc::clone(held)),
        }
    }

    /// A further login that nobody watches.
    async fn log_in(&self) -> Result<Arc<Connection>, RemoteError> {
        if self.refused.load(Ordering::Acquire) {
            return Err(RemoteError::AuthRejected);
        }
        let connection = Connection::open(&self.target, &self.trusted, &self.credential).await;
        if matches!(
            connection,
            Err(RemoteError::AuthRejected | RemoteError::AgentKeysRejected { .. })
        ) {
            self.refused.store(true, Ordering::Release);
        }
        connection.map(Arc::new)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use russh::Disconnect;
    use russh::keys::{HashAlg, PrivateKey, ssh_key::private::Ed25519Keypair};
    use secrecy::SecretString;
    use sluice_core::Protocol;

    use super::*;
    use crate::ssh::stub::{PASSWORD, Server, serve};

    fn line(host: &str, port: u16, user: &str, fingerprint: &str) -> Line {
        Line {
            target: Target {
                protocol: Protocol::Sftp,
                host: host.into(),
                port,
                user: user.into(),
                via: None,
            },
            trusted: HostKey {
                algorithm: "ssh-ed25519".into(),
                fingerprint: fingerprint.into(),
            },
            credential: Credential::Password(SecretString::from("made up")),
            connections: Use::Fresh,
            refused: AtomicBool::new(false),
        }
    }

    #[test]
    fn only_the_same_account_on_the_same_server_takes_over() {
        let old = line("web.test", 22, "deploy", "one");
        assert!(old.same_account(&line("web.test", 22, "deploy", "one")));
        for other in [
            line("db.test", 22, "deploy", "one"),
            line("web.test", 2222, "deploy", "one"),
            line("web.test", 22, "root", "one"),
            line("web.test", 22, "deploy", "two"),
        ] {
            assert!(!old.same_account(&other));
        }
    }

    /// A line with a first connection to a server inside the test, used as `how` says.
    async fn open_line(how: fn(Arc<Connection>) -> Use) -> (Line, Arc<Connection>) {
        let host_key = PrivateKey::from(Ed25519Keypair::from_seed(&[1; 32]));
        let fingerprint = host_key.public_key().fingerprint(HashAlg::Sha256);
        let server = Server {
            password_only: true,
            ..Server::default()
        };
        let port = serve(server, host_key).await;
        let mut line = line("127.0.0.1", port, "deploy", &fingerprint.to_string());
        line.credential = Credential::Password(SecretString::from(PASSWORD));
        let first = line.connection().await.expect("a login");
        line.connections = how(Arc::clone(&first));
        (line, first)
    }

    async fn cut(connection: &Connection) {
        let goodbye = connection
            .handle
            .disconnect(Disconnect::ByApplication, "", "en");
        goodbye.await.expect("goodbye");
        while !connection.is_closed() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test]
    async fn a_shared_connection_is_opened_again_without_asking() {
        let (line, first) = open_line(|first| Use::Shared(Mutex::new(first))).await;
        let same = line.connection().await.expect("still there");
        assert!(Arc::ptr_eq(&first, &same));

        cut(&first).await;
        let next = line.connection().await.expect("a new one");

        assert!(!Arc::ptr_eq(&first, &next) && !next.is_closed());
        assert!(!line.is_lost());
    }

    #[tokio::test]
    async fn a_refused_login_is_not_tried_again() {
        let (mut line, _first) = open_line(|_| Use::Fresh).await;
        let right = Credential::Password(SecretString::from(PASSWORD));
        line.credential = Credential::Password(SecretString::from("changed since"));
        let refused = line.connection().await;
        assert!(matches!(refused, Err(RemoteError::AuthRejected)));

        // It would work now, so another refusal shows that the server was not asked.
        line.credential = right;
        let again = line.connection().await;

        assert!(matches!(again, Err(RemoteError::AuthRejected)));
    }

    #[tokio::test]
    async fn a_held_connection_is_lost_for_good() {
        let (line, first) = open_line(Use::Held).await;

        cut(&first).await;

        assert!(line.is_lost());
        let next = line.connection().await;
        assert!(matches!(next, Err(RemoteError::Disconnected)));
    }
}

//! The way to one account: a new login for every connection, or the one connection that
//! the user logged in to.

use std::sync::Arc;

use sluice_core::HostKey;

use super::{Connection, Credential};
use crate::{Questions, RemoteError, Target};

/// Gets connections to one account, however its login went the first time.
pub(crate) struct Line {
    target: Target,
    trusted: HostKey,
    credential: Credential,
    /// Where the login took an answer of the user, another one would ask again. So this
    /// connection is shared, and once it is lost only the user can open the next.
    held: Option<Arc<Connection>>,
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
        let held = first.was_asked().then(|| Arc::clone(&first));
        let line = Self {
            target,
            trusted,
            credential,
            held,
        };
        Ok((line, first))
    }

    /// Whether the shared connection is gone, which only a new login replaces.
    pub(crate) fn is_lost(&self) -> bool {
        self.held.as_ref().is_some_and(|held| held.is_closed())
    }

    /// Whether `other` goes to the same account of the same server.
    pub(crate) fn same_account(&self, other: &Self) -> bool {
        self.target == other.target && self.trusted == other.trusted
    }

    /// The shared connection, or a new one of its own.
    pub(crate) async fn connection(&self) -> Result<Arc<Connection>, RemoteError> {
        match &self.held {
            Some(held) if held.is_closed() => Err(RemoteError::Disconnected),
            Some(held) => Ok(Arc::clone(held)),
            None => Connection::open(&self.target, &self.trusted, &self.credential)
                .await
                .map(Arc::new),
        }
    }
}

#[cfg(test)]
mod tests {
    use secrecy::SecretString;
    use sluice_core::Protocol;

    use super::*;

    fn line(host: &str, port: u16, user: &str, fingerprint: &str) -> Line {
        Line {
            target: Target {
                protocol: Protocol::Sftp,
                host: host.into(),
                port,
                user: user.into(),
            },
            trusted: HostKey {
                algorithm: "ssh-ed25519".into(),
                fingerprint: fingerprint.into(),
            },
            credential: Credential::Password(SecretString::from("made up")),
            held: None,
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
}

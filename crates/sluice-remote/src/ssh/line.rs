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

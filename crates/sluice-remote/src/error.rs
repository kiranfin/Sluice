//! Why something on a server failed.

use sluice_core::Stamp;

/// Why an upload may only happen by writing into the file itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectWrite {
    /// The folder takes no temporary file.
    ClosedFolder,
    /// A temporary file would be open to more people than the file it replaces.
    Permissions,
}

/// Why sudo does not run anything here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoRoot {
    /// The account may not use it, or not for this.
    NotAllowed,
    /// It only runs in a terminal.
    NeedsTerminal,
    /// The server has none.
    Missing,
    /// It said something else, or nothing for too long.
    Unanswered,
}

/// Everything that can go wrong, in the terms the app needs to react.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    /// No connection could be established.
    #[error("the server cannot be reached: {0}")]
    Unreachable(String),
    /// The server's key differs from the trusted one. Nothing secret was sent.
    #[error("host key mismatch: expected {expected}, got {actual}")]
    HostKeyChanged {
        /// Fingerprint that was trusted.
        expected: String,
        /// Fingerprint the server presented now.
        actual: String,
    },
    /// The jump host allows no connection to go through it.
    #[error("the jump host allows no forwarding")]
    NoForwarding,
    /// The jump host cannot open a connection to the server behind it.
    #[error("the jump host cannot reach the server")]
    JumpUnreachable,
    /// The server presented no host key.
    #[error("the server sent no host key")]
    NoHostKey,
    /// The server refused the login.
    #[error("the server rejected the login")]
    AuthRejected,
    /// The server refused after the user had answered one of its questions.
    #[error("the server rejected the answers")]
    AnswerRejected,
    /// The login is by SSH agent and none is running.
    #[error("no SSH agent is running")]
    NoAgent,
    /// The SSH agent holds no key.
    #[error("the SSH agent holds no key")]
    AgentEmpty,
    /// The SSH agent does not hold the key chosen for the server; holds its comment.
    #[error("the SSH agent does not hold the key {0}")]
    AgentKeyMissing(String),
    /// The SSH agent did not sign, such as when its question was answered with no.
    #[error("the SSH agent did not sign")]
    AgentDeclined,
    /// The server took none of the keys of the SSH agent that were offered to it.
    #[error("the server rejected {tried} of {held} keys of the SSH agent")]
    AgentKeysRejected {
        /// It was the one chosen for the server.
        chosen: bool,
        /// How many were offered.
        tried: usize,
        /// How many the agent holds.
        held: usize,
    },
    /// The server ended the connection while a question waited for the user.
    #[error("the server ended the login while a question was open")]
    HungUp,
    /// The server allows no further session on this connection.
    #[error("the server allows no further session")]
    NoChannel,
    /// The key file is encrypted and no passphrase was given.
    #[error("the key file needs a passphrase")]
    PassphraseRequired,
    /// The key file could not be decrypted with the passphrase.
    #[error("the passphrase does not fit the key file")]
    PassphraseRejected,
    /// The key file is missing or in an unknown format.
    #[error("the key file cannot be read: {0}")]
    KeyUnreadable(String),
    /// The server offers no TLS. Nothing secret was sent.
    #[error("the server offers no encrypted connection")]
    NoTls,
    /// The server does not say clearly enough where a link leads.
    #[error("the link cannot be followed")]
    LinkUnfollowed,
    /// sudo asks for the password of the account and none that works is known.
    #[error("sudo asks for the password")]
    NeedsRootPassword {
        /// The one that was known did not work and has been forgotten.
        rejected: bool,
    },
    /// sudo cannot be used.
    #[error("sudo cannot be used: {0:?}")]
    NoRoot(NoRoot),
    /// `visudo` refuses the new sudoers file, so nothing was changed; holds what it says.
    #[error("visudo refuses the file: {0}")]
    BrokenSudoers(String),
    /// The server takes logins but offers no shell.
    #[error("the server offers no shell")]
    NoShell,
    /// The server knows no command to change rights.
    #[error("the server cannot change rights")]
    ChmodUnsupported,
    /// The account may not do this.
    #[error("permission denied")]
    PermissionDenied,
    /// The file or folder does not exist.
    #[error("no such file or folder")]
    NotFound,
    /// The connection is gone.
    #[error("the connection was lost")]
    Disconnected,
    /// The login to renew would go to another account or to a server with another key.
    #[error("the next login leads somewhere else")]
    ServerChanged,
    /// Something of that name is already there.
    #[error("something of that name is already there")]
    AlreadyExists,
    /// The file is not what the upload was allowed to replace; holds what is there now.
    #[error("the file on the server has changed")]
    Changed(Option<Stamp>),
    /// A temporary file will not do. Writing into the file itself would work.
    #[error("only writing into the file itself works: {0:?}")]
    NeedsDirectWrite(DirectWrite),
    /// Replacing was interrupted, and the old file may still lie under the name held here.
    #[error("the old file may lie at {0}")]
    SetAside(String),
    /// The user stopped it.
    #[error("cancelled")]
    Cancelled,
    /// The copy is not as long as its source.
    #[error("incomplete: {actual} of {expected} bytes")]
    Incomplete {
        /// Size of the source.
        expected: u64,
        /// Size of the copy.
        actual: u64,
    },
    /// This PC could not store the old file, so it was not replaced.
    #[error("the old version cannot be stored: {0}")]
    NoVersion(String),
    /// A file of this PC could not be read or written.
    #[error("local file: {0}")]
    Local(std::io::Error),
    /// Anything else the server or the protocol reported.
    #[error("{0}")]
    Protocol(String),
}

impl RemoteError {
    /// Whether the server did not answer, so that the same request may work later.
    #[must_use]
    pub fn is_offline(&self) -> bool {
        matches!(self, Self::Disconnected | Self::Unreachable(_))
    }

    /// Whether the connection is the trouble and not what was asked, so that a new one may
    /// do it.
    #[must_use]
    pub fn is_connection_lost(&self) -> bool {
        self.is_offline()
            || matches!(
                self,
                Self::AuthRejected | Self::HostKeyChanged { .. } | Self::AgentKeysRejected { .. }
            )
    }

    /// A failure of a file of this PC.
    pub(crate) fn local(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        // An error of Windows keeps its kind, which says what to tell the user.
        Self::Local(match error.into().downcast::<std::io::Error>() {
            Ok(error) => *error,
            Err(other) => std::io::Error::other(other),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn an_error_of_this_pc_keeps_its_kind() {
        let denied = RemoteError::local(Error::from(ErrorKind::PermissionDenied));
        assert!(matches!(
            denied,
            RemoteError::Local(error) if error.kind() == ErrorKind::PermissionDenied
        ));
    }
}

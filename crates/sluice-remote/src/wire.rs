//! What one connection can do, in the smallest steps. Transfers, deleting and the rest are
//! built from these once, for every protocol.

use std::{future::Future, sync::Arc};

use sluice_core::{Entry, RemotePath, TerminalSize};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::{Execution, RemoteError, Shell, ssh::Connection};

/// What a path leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeKind {
    File,
    Folder,
    /// Only reported by [`Wire::peek`].
    Link,
}

/// The details of one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Node {
    pub(crate) kind: NodeKind,
    pub(crate) size: u64,
    pub(crate) modified: Option<i64>,
    pub(crate) permissions: Option<u32>,
    /// User and group, where the protocol tells.
    pub(crate) owner: Option<(u32, u32)>,
}

/// Content of a server file as it arrives.
pub(crate) type Reader = Box<dyn AsyncRead + Send + Unpin>;
/// Content on its way to a server file. Complete only after a successful shutdown.
pub(crate) type Writer = Box<dyn AsyncWrite + Send + Unpin>;

/// A step under way on one connection.
pub(crate) trait Answer<T>: Future<Output = Result<T, RemoteError>> + Send {}

impl<T, F: Future<Output = Result<T, RemoteError>> + Send> Answer<T> for F {}

/// One connection to a server.
pub(crate) trait Wire: Send + Sync + 'static {
    /// Whether the connection still stands.
    fn is_alive(&self) -> bool;

    /// How much of an unfinished copy is written again when resuming.
    fn rewind(&self) -> u64;

    fn home(&self) -> impl Answer<RemotePath>;

    fn list(&self, folder: &RemotePath) -> impl Answer<Vec<Entry>>;

    /// The path itself, without following a link; `None` if nothing is there.
    fn peek(&self, path: &RemotePath) -> impl Answer<Option<Node>>;

    /// What the path leads to; `None` if nothing is there.
    fn stat(&self, path: &RemotePath) -> impl Answer<Option<Node>>;

    /// The real path a link stands for.
    fn resolve(&self, path: &RemotePath) -> impl Answer<RemotePath>;

    /// Whether what is shown as `folder` is a link that leads somewhere else. Only asked
    /// where listings cannot be trusted to say so.
    fn is_linked_folder(&self, _folder: &RemotePath) -> impl Answer<bool> {
        std::future::ready(Ok(false))
    }

    fn make_folder(&self, folder: &RemotePath) -> impl Answer<()>;

    fn remove_file(&self, path: &RemotePath) -> impl Answer<()>;

    fn remove_folder(&self, folder: &RemotePath) -> impl Answer<()>;

    /// Renames, and fails if `to` exists.
    fn rename(&self, from: &RemotePath, to: &RemotePath) -> impl Answer<()>;

    /// Renames over `to` in one step. `false` if the server cannot do that.
    fn replace(&self, from: &RemotePath, to: &RemotePath) -> impl Answer<bool>;

    /// Hands a file to another user and group, where the protocol can.
    fn set_owner(&self, _path: &RemotePath, _owner: (u32, u32)) -> impl Answer<()> {
        std::future::ready(Ok(()))
    }

    fn set_attributes(
        &self,
        path: &RemotePath,
        modified: Option<i64>,
        permissions: Option<u32>,
    ) -> impl Answer<()>;

    /// Reads from `offset` on.
    fn reader(&self, path: &RemotePath, offset: u64) -> impl Answer<Reader>;

    /// Whether the file itself can be opened for writing, asked without touching it. Where
    /// that cannot be asked, the writing has to show it.
    fn may_write(&self, _path: &RemotePath) -> impl Answer<bool> {
        std::future::ready(Ok(true))
    }

    /// Writes from `offset` on; from the start, the file is emptied first.
    fn writer(&self, path: &RemotePath, offset: u64) -> impl Answer<Writer>;
}

/// Opens further connections to the same account.
pub(crate) trait Dialer: Send + Sync + 'static {
    type Wire: Wire;

    fn dial(&self) -> impl Future<Output = Result<Self::Wire, RemoteError>> + Send;

    /// Whether only the user can open further connections now, by logging in again.
    fn is_lost(&self) -> bool {
        false
    }

    /// Whether `other` leads to the same account of the same server, so that it can take
    /// over from this one.
    fn same_account(&self, _other: &Self) -> bool {
        false
    }

    /// The SSH connection that `sudo` runs on. FTP and FTPS have none.
    fn ssh(&self) -> impl Future<Output = Result<Arc<Connection>, RemoteError>> + Send {
        std::future::ready(Err(RemoteError::NoShell))
    }

    /// Starts a shell over a connection of its own, in `folder` if one is given.
    fn shell(
        &self,
        size: TerminalSize,
        folder: Option<RemotePath>,
    ) -> impl Future<Output = Result<Shell, RemoteError>> + Send;

    /// Runs one line in the login shell over a connection of its own.
    fn execute(
        &self,
        line: String,
        folder: Option<RemotePath>,
    ) -> impl Future<Output = Result<Execution, RemoteError>> + Send;

    /// Follows a file of the server over a connection of its own.
    fn follow(
        &self,
        path: RemotePath,
    ) -> impl Future<Output = Result<Execution, RemoteError>> + Send;
}

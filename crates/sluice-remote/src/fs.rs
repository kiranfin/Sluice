//! The one interface for all protocols.

use std::{future::Future, pin::Pin, sync::Arc};

use sluice_core::{Entry, HostKey, RemotePath, TerminalSize};

use crate::{Control, Job, Receipt, RemoteError, Shell, Target, ssh::Credential};

/// A network operation under way. It runs on its own and may be awaited anywhere.
pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, RemoteError>> + Send>>;

/// The files of a server.
pub trait RemoteFs: Send + Sync {
    /// The folder the account starts in.
    fn home(&self) -> Pending<RemotePath>;

    /// Everything directly inside `folder`, in no particular order.
    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>>;

    /// Creates `folder` and whatever is missing above it. An existing folder is fine.
    fn make_folder(&self, folder: RemotePath) -> Pending<()>;

    /// Gives a file or folder another name. Never replaces anything.
    fn rename(&self, from: RemotePath, to: RemotePath) -> Pending<()>;

    /// Removes a file, or a folder with everything in it. Links are removed, not followed.
    fn delete(&self, path: RemotePath) -> Pending<()>;

    /// Copies one file over a connection of its own. `control` shows the progress and
    /// stops it.
    fn transfer(&self, job: Job, control: Arc<Control>) -> Pending<Receipt>;

    /// Starts the login shell of the account over a connection of its own.
    fn shell(&self, size: TerminalSize) -> Pending<Shell>;
}

/// How a server proves that it is the one that is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    /// Plain FTP proves nothing and protects nothing.
    Unprotected,
    /// A certificate that Windows trusts for this name.
    Certified,
    /// A key or certificate that only the user can judge.
    Key(HostKey),
}

/// Opens connections.
pub trait Connector: Send + Sync {
    /// What the server identifies itself with, read without logging in.
    fn identify(&self, target: Target) -> Pending<Identity>;

    /// Connects and logs in, but only to a server that proves to be `trusted`.
    fn connect(
        &self,
        target: Target,
        trusted: Identity,
        credential: Credential,
    ) -> Pending<Arc<dyn RemoteFs>>;
}

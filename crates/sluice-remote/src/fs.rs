//! The one interface for all protocols.

use std::{future::Future, pin::Pin, sync::Arc};

use sluice_core::{Entry, HostKey, RemotePath};

use crate::{
    RemoteError,
    ssh::{Credential, Target},
};

/// A network operation under way. It runs on its own and may be awaited anywhere.
pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, RemoteError>> + Send>>;

/// The files of a server.
pub trait RemoteFs: Send + Sync {
    /// The folder the account starts in.
    fn home(&self) -> Pending<RemotePath>;

    /// Everything directly inside `folder`, in no particular order.
    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>>;
}

/// Opens connections.
pub trait Connector: Send + Sync {
    /// The key the server identifies itself with, read without logging in.
    fn host_key(&self, host: String, port: u16) -> Pending<HostKey>;

    /// Connects and logs in, but only if the server presents `trusted`.
    fn connect(
        &self,
        target: Target,
        trusted: HostKey,
        credential: Credential,
    ) -> Pending<Arc<dyn RemoteFs>>;
}

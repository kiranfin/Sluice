//! SFTP behind [`RemoteFs`], with a runtime of its own so that the app never needs one.

mod wire;

use std::{io, sync::Arc};

use sluice_core::HostKey;
use tokio::runtime::Runtime;

use crate::{
    Connector, Pending, RemoteFs,
    files::{Files, run},
    ssh::{Credential, Target, probe_host_key},
};
use wire::SftpDialer;

/// Opens SFTP connections.
pub struct SftpConnector {
    handle: tokio::runtime::Handle,
    // Only taken out when the connector is dropped.
    runtime: Option<Runtime>,
}

impl Drop for SftpConnector {
    fn drop(&mut self) {
        // Does not wait, so that dropping is safe inside another runtime too.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

impl SftpConnector {
    /// A connector with two network threads.
    ///
    /// # Errors
    ///
    /// Fails if the threads cannot be started.
    pub fn new() -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("sluice-network")
            .enable_all()
            .build()?;
        Ok(Self {
            handle: runtime.handle().clone(),
            runtime: Some(runtime),
        })
    }
}

impl Connector for SftpConnector {
    fn host_key(&self, host: String, port: u16) -> Pending<HostKey> {
        run(
            &self.handle,
            async move { probe_host_key(&host, port).await },
        )
    }

    fn connect(
        &self,
        target: Target,
        trusted: HostKey,
        credential: Credential,
    ) -> Pending<Arc<dyn RemoteFs>> {
        let runtime = self.handle.clone();
        run(&self.handle, async move {
            // Transfers log in again with the same data, against the same trusted key.
            let dialer = SftpDialer::new(target, trusted, credential);
            let browse = dialer.open().await?;
            Ok(Arc::new(Files::new(runtime, browse, dialer)) as Arc<dyn RemoteFs>)
        })
    }
}

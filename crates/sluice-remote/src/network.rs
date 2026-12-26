//! The connector of the app: every protocol behind one interface, with a runtime of its own
//! so that the app never needs one.

use std::{io, sync::Arc};

use sluice_core::{HostKey, Protocol};
use tokio::runtime::{Handle, Runtime};

use crate::{
    Connector, Gate, Identity, Pending, Questions, RemoteError, RemoteFs, Target,
    files::{Files, run},
    ftp::{self, FtpDialer, Roots, Security},
    sftp::SftpWire,
    ssh::{Credential, HeldKey, Line, held_keys, probe_host_key},
    wire::Dialer,
};

/// Opens SFTP, FTPS and FTP connections.
pub struct NetworkConnector {
    handle: Handle,
    // Only taken out when the connector is dropped.
    runtime: Option<Runtime>,
    roots: Roots,
}

impl Drop for NetworkConnector {
    fn drop(&mut self) {
        // Does not wait, so that dropping is safe inside another runtime too.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

impl NetworkConnector {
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
            roots: Roots::default(),
        })
    }
}

/// Opens the browsing connection and keeps the dialer for those of the transfers.
async fn open<D: Dialer>(runtime: Handle, dialer: D) -> Result<Arc<dyn RemoteFs>, RemoteError> {
    let browse = dialer.dial().await?;
    Ok(Arc::new(Files::new(runtime, browse, dialer)))
}

/// Only SFTP goes through a jump host. Anything else would go there directly.
fn direct_unless_ssh(target: &Target) -> Result<(), RemoteError> {
    if target.via.is_some() && target.protocol != Protocol::Sftp {
        return Err(RemoteError::NoForwarding);
    }
    Ok(())
}

impl Connector for NetworkConnector {
    fn identify(&self, target: Target, known: Option<HostKey>) -> Pending<Identity> {
        let roots = self.roots.clone();
        run(&self.handle, async move {
            direct_unless_ssh(&target)?;
            match target.protocol {
                Protocol::Sftp => {
                    let key = probe_host_key(&target, known.as_ref()).await?;
                    Ok(Identity::Key(key))
                }
                Protocol::Ftps => ftp::identify(&target, &roots).await,
                Protocol::Ftp => Ok(Identity::Unprotected),
            }
        })
    }

    fn enter(
        &self,
        target: Target,
        trusted: HostKey,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Gate> {
        run(&self.handle, async move {
            if target.protocol != Protocol::Sftp {
                return Err(RemoteError::NoForwarding);
            }
            let (line, first) = Line::open(target, trusted, credential, &questions).await?;
            Ok(line.into_gate(first))
        })
    }

    fn agent_keys(&self) -> Pending<Vec<HeldKey>> {
        run(&self.handle, held_keys())
    }

    fn connect(
        &self,
        target: Target,
        trusted: Identity,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Arc<dyn RemoteFs>> {
        let runtime = self.handle.clone();
        let roots = self.roots.clone();
        // Transfers log in again with the same data, against the same trusted identity.
        run(&self.handle, async move {
            direct_unless_ssh(&target)?;
            if target.protocol == Protocol::Sftp {
                let Identity::Key(key) = trusted else {
                    return Err(RemoteError::NoHostKey);
                };
                let (line, first) = Line::open(target, key, credential, &questions).await?;
                let browse = SftpWire::over(first).await?;
                let files: Arc<dyn RemoteFs> = Arc::new(Files::new(runtime, browse, line));
                return Ok(files);
            }
            // FTP knows no key files.
            let Credential::Password(password) = credential else {
                return Err(RemoteError::AuthRejected);
            };
            let security = Security::of(target.protocol, trusted)?;
            open(runtime, FtpDialer::new(target, security, password, roots)).await
        })
    }
}

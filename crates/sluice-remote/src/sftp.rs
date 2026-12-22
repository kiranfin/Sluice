//! SFTP behind [`RemoteFs`], with a runtime of its own so that the app never needs one.

use std::{future::Future, io, sync::Arc};

use russh_sftp::client::{SftpSession, error::Error as SftpError, fs::DirEntry};
use russh_sftp::protocol::StatusCode;
use sluice_core::{Entry, EntryKind, HostKey, RemotePath};
use tokio::runtime::{Handle, Runtime};

use crate::{
    Connector, Pending, RemoteError, RemoteFs,
    ssh::{Connection, Credential, Target, probe_host_key},
};

/// Starts `work` on the runtime; the result can be awaited from any executor.
fn run<T: Send + 'static>(
    runtime: &Handle,
    work: impl Future<Output = Result<T, RemoteError>> + Send + 'static,
) -> Pending<T> {
    let task = runtime.spawn(work);
    Box::pin(async move {
        task.await
            .unwrap_or_else(|error| Err(RemoteError::Protocol(error.to_string())))
    })
}

/// Opens SFTP connections.
pub struct SftpConnector {
    handle: Handle,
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
            let connection = Connection::open(&target, &trusted, &credential).await?;
            let session = connection.sftp().await?;
            let files = SftpFiles {
                runtime,
                session: Arc::new(session),
                connection: Arc::new(connection),
            };
            Ok(Arc::new(files) as Arc<dyn RemoteFs>)
        })
    }
}

struct SftpFiles {
    runtime: Handle,
    session: Arc<SftpSession>,
    // Dropping the connection closes it, so it lives as long as the files.
    connection: Arc<Connection>,
}

impl RemoteFs for SftpFiles {
    fn home(&self) -> Pending<RemotePath> {
        let (session, connection) = (Arc::clone(&self.session), Arc::clone(&self.connection));
        run(&self.runtime, async move {
            match session.canonicalize(".").await {
                Ok(path) => Ok(RemotePath::parse(&path)),
                Err(error) => Err(explain(error, &connection)),
            }
        })
    }

    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>> {
        let (session, connection) = (Arc::clone(&self.session), Arc::clone(&self.connection));
        run(&self.runtime, async move {
            let items = session
                .read_dir(folder.as_str())
                .await
                .map_err(|error| explain(error, &connection))?;
            let mut entries = Vec::new();
            for item in items {
                // A name that would lead out of the folder is not shown at all.
                if let Some(path) = folder.join(&item.file_name()) {
                    entries.push(entry(&session, &path, &item).await);
                }
            }
            Ok(entries)
        })
    }
}

/// Turns a directory item into an entry; a link counts as what it points to.
async fn entry(session: &SftpSession, path: &RemotePath, item: &DirEntry) -> Entry {
    let mut metadata = item.metadata();
    if item.file_type().is_symlink() {
        // A broken link stays a file.
        if let Ok(target) = session.metadata(path.as_str()).await {
            metadata = target;
        }
    }
    let name = item.file_name();
    Entry {
        kind: if metadata.file_type().is_dir() {
            EntryKind::Folder
        } else {
            EntryKind::File
        },
        size: metadata.len(),
        modified: metadata.mtime.map(i64::from),
        hidden: name.starts_with('.'),
        name,
    }
}

fn explain(error: SftpError, connection: &Connection) -> RemoteError {
    if connection.is_closed() {
        return RemoteError::Disconnected;
    }
    match error {
        SftpError::Status(status) => match status.status_code {
            StatusCode::PermissionDenied => RemoteError::PermissionDenied,
            StatusCode::NoSuchFile => RemoteError::NotFound,
            StatusCode::NoConnection | StatusCode::ConnectionLost => RemoteError::Disconnected,
            _ => RemoteError::Protocol(status.error_message),
        },
        other => RemoteError::Protocol(other.to_string()),
    }
}

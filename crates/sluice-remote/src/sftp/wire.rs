//! One SFTP session on an SSH connection, which may carry others too.

use std::{io::SeekFrom, sync::Arc};

use russh_sftp::client::{SftpSession, error::Error as SftpError, fs::DirEntry};
use russh_sftp::protocol::{FileAttributes, FileType, OpenFlags, StatusCode};
use sluice_core::{Entry, EntryKind, RemotePath, TerminalSize};
use tokio::io::{AsyncSeekExt, AsyncWriteExt as _};

use crate::{
    Execution, RemoteError, Shell,
    ssh::{Connection, Line},
    wire::{Dialer, Node, NodeKind, Reader, Wire, Writer},
};

/// How long one request may wait for its answer. Uploads queue several packets, which takes
/// a while on a slow line.
const REQUEST_SECONDS: u64 = 120;
/// More than can be on its way at once, so that resuming leaves no gap.
const REWIND: u64 = 8 * 1024 * 1024;

impl Dialer for Line {
    type Wire = SftpWire;

    fn is_lost(&self) -> bool {
        Line::is_lost(self)
    }

    fn same_account(&self, other: &Self) -> bool {
        Line::same_account(self, other)
    }

    async fn dial(&self) -> Result<SftpWire, RemoteError> {
        SftpWire::over(self.connection().await?).await
    }

    async fn ssh(&self) -> Result<Arc<Connection>, RemoteError> {
        Line::connection(self).await
    }

    async fn shell(
        &self,
        size: TerminalSize,
        folder: Option<RemotePath>,
    ) -> Result<Shell, RemoteError> {
        let connection = self.connection().await?;
        connection.shell(size, folder.as_ref()).await
    }

    async fn execute(
        &self,
        line: String,
        folder: Option<RemotePath>,
    ) -> Result<Execution, RemoteError> {
        let connection = self.connection().await?;
        connection.execute(&line, folder.as_ref()).await
    }

    async fn follow(&self, path: RemotePath) -> Result<Execution, RemoteError> {
        let connection = self.connection().await?;
        connection.follow(&path).await
    }
}

pub(crate) struct SftpWire {
    session: SftpSession,
    // Dropping the last user of a connection closes it, so it lives as long as the session.
    connection: Arc<Connection>,
}

impl SftpWire {
    /// A session of its own on `connection`.
    pub(crate) async fn over(connection: Arc<Connection>) -> Result<Self, RemoteError> {
        let session = connection.sftp().await?;
        session.set_timeout(REQUEST_SECONDS);
        Ok(Self {
            session,
            connection,
        })
    }

    fn explain(&self, error: SftpError) -> RemoteError {
        if self.connection.is_closed() {
            return RemoteError::Disconnected;
        }
        match error {
            SftpError::Status(status) => match status.status_code {
                StatusCode::PermissionDenied => RemoteError::PermissionDenied,
                StatusCode::NoSuchFile => RemoteError::NotFound,
                StatusCode::NoConnection | StatusCode::ConnectionLost => RemoteError::Disconnected,
                _ => RemoteError::Protocol(status.error_message),
            },
            SftpError::Timeout => RemoteError::Disconnected,
            other => RemoteError::Protocol(other.to_string()),
        }
    }

    /// Turns "no such file" into `None`.
    fn found(
        &self,
        answer: Result<FileAttributes, SftpError>,
    ) -> Result<Option<Node>, RemoteError> {
        match answer {
            Ok(attributes) => Ok(Some(node(&attributes))),
            Err(error) => match self.explain(error) {
                RemoteError::NotFound => Ok(None),
                other => Err(other),
            },
        }
    }

    /// Turns a directory item into an entry; a link counts as what it points to.
    async fn entry(&self, path: &RemotePath, item: &DirEntry) -> Entry {
        let mut metadata = item.metadata();
        let link = item.file_type().is_symlink();
        if link {
            // A broken link stays a file.
            if let Ok(target) = self.session.metadata(path.as_str()).await {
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
            link,
            permissions: metadata.permissions.map(|mode| mode & 0o7777),
            name,
        }
    }
}

fn node(attributes: &FileAttributes) -> Node {
    Node {
        kind: match attributes.file_type() {
            FileType::Dir => NodeKind::Folder,
            FileType::Symlink => NodeKind::Link,
            FileType::File | FileType::Other => NodeKind::File,
        },
        size: attributes.len(),
        modified: attributes.mtime.map(i64::from),
        permissions: attributes.permissions.map(|mode| mode & 0o7777),
        owner: attributes.uid.zip(attributes.gid),
    }
}

impl Wire for SftpWire {
    fn is_alive(&self) -> bool {
        !self.connection.is_closed()
    }

    fn rewind(&self) -> u64 {
        REWIND
    }

    async fn home(&self) -> Result<RemotePath, RemoteError> {
        let path = self.session.canonicalize(".").await;
        path.map(|path| RemotePath::parse(&path))
            .map_err(|error| self.explain(error))
    }

    async fn list(&self, folder: &RemotePath) -> Result<Vec<Entry>, RemoteError> {
        let items = self.session.read_dir(folder.as_str()).await;
        let items = items.map_err(|error| self.explain(error))?;
        let mut entries = Vec::new();
        for item in items {
            // A name that would lead out of the folder is not shown at all.
            if let Some(path) = folder.join(&item.file_name()) {
                entries.push(self.entry(&path, &item).await);
            }
        }
        Ok(entries)
    }

    async fn peek(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        let answer = self.session.symlink_metadata(path.as_str()).await;
        self.found(answer)
    }

    async fn stat(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        let answer = self.session.metadata(path.as_str()).await;
        self.found(answer)
    }

    async fn resolve(&self, path: &RemotePath) -> Result<RemotePath, RemoteError> {
        let real = self.session.canonicalize(path.as_str()).await;
        real.map(|path| RemotePath::parse(&path))
            .map_err(|error| self.explain(error))
    }

    async fn make_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let made = self.session.create_dir(folder.as_str()).await;
        made.map_err(|error| self.explain(error))
    }

    async fn remove_file(&self, path: &RemotePath) -> Result<(), RemoteError> {
        let removed = self.session.remove_file(path.as_str()).await;
        removed.map_err(|error| self.explain(error))
    }

    async fn remove_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let removed = self.session.remove_dir(folder.as_str()).await;
        removed.map_err(|error| self.explain(error))
    }

    async fn rename(&self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        let renamed = self.session.rename(from.as_str(), to.as_str()).await;
        renamed.map_err(|error| self.explain(error))
    }

    async fn replace(&self, from: &RemotePath, to: &RemotePath) -> Result<bool, RemoteError> {
        let renamed = self.session.posix_rename(from.as_str(), to.as_str()).await;
        renamed.map_err(|error| self.explain(error))
    }

    async fn set_owner(
        &self,
        path: &RemotePath,
        (uid, gid): (u32, u32),
    ) -> Result<(), RemoteError> {
        let attributes = FileAttributes {
            uid: Some(uid),
            gid: Some(gid),
            ..FileAttributes::empty()
        };
        let set = self.session.set_metadata(path.as_str(), attributes).await;
        set.map_err(|error| self.explain(error))
    }

    async fn set_attributes(
        &self,
        path: &RemotePath,
        modified: Option<i64>,
        permissions: Option<u32>,
    ) -> Result<(), RemoteError> {
        // SFTP version 3 counts seconds in 32 bits.
        let modified = modified.and_then(|seconds| u32::try_from(seconds).ok());
        let attributes = FileAttributes {
            atime: modified,
            mtime: modified,
            permissions,
            ..FileAttributes::empty()
        };
        let set = self.session.set_metadata(path.as_str(), attributes).await;
        set.map_err(|error| match error {
            SftpError::Status(status)
                if status.status_code == StatusCode::OpUnsupported && permissions.is_some() =>
            {
                RemoteError::ChmodUnsupported
            }
            other => self.explain(other),
        })
    }

    async fn may_write(&self, path: &RemotePath) -> Result<bool, RemoteError> {
        // Without the flags to create or empty it, so that nothing changes.
        let opened = self
            .session
            .open_with_flags(path.as_str(), OpenFlags::WRITE);
        match opened.await.map_err(|error| self.explain(error)) {
            Ok(mut file) => {
                let closed = file.shutdown().await;
                closed.map_err(|error| RemoteError::Protocol(error.to_string()))?;
                Ok(true)
            }
            Err(RemoteError::PermissionDenied) => Ok(false),
            Err(error) => Err(error),
        }
    }

    async fn reader(&self, path: &RemotePath, offset: u64) -> Result<Reader, RemoteError> {
        let file = self.session.open(path.as_str()).await;
        let mut file = file.map_err(|error| self.explain(error))?;
        if offset > 0 {
            let sought = file.seek(SeekFrom::Start(offset)).await;
            sought.map_err(|error| RemoteError::Protocol(error.to_string()))?;
        }
        Ok(Box::new(file))
    }

    async fn writer(&self, path: &RemotePath, offset: u64) -> Result<Writer, RemoteError> {
        let mut flags = OpenFlags::WRITE | OpenFlags::CREATE;
        if offset == 0 {
            flags |= OpenFlags::TRUNCATE;
        }
        let file = self.session.open_with_flags(path.as_str(), flags).await;
        let mut file = file.map_err(|error| self.explain(error))?;
        if offset > 0 {
            let sought = file.seek(SeekFrom::Start(offset)).await;
            sought.map_err(|error| RemoteError::Protocol(error.to_string()))?;
        }
        Ok(Box::new(file))
    }
}

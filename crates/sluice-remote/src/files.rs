//! [`RemoteFs`] for every protocol that offers [`Wire`]s.

use std::sync::Arc;

use sluice_core::{Entry, RemotePath, TerminalSize};
use tokio::runtime::Handle;

use crate::{
    Control, Job, ModeJob, ModeReport, ModeRun, Pending, Receipt, RemoteError, RemoteFs, Shell,
    chmod, ops,
    transfer::{self, Pool},
    wire::{Dialer, Wire},
};

/// Starts `work` on the runtime; the result can be awaited from any executor.
pub(crate) fn run<T: Send + 'static>(
    runtime: &Handle,
    work: impl Future<Output = Result<T, RemoteError>> + Send + 'static,
) -> Pending<T> {
    let task = runtime.spawn(work);
    Box::pin(async move {
        task.await
            .unwrap_or_else(|error| Err(RemoteError::Protocol(error.to_string())))
    })
}

/// A connected account: one connection for browsing, more for transfers.
pub(crate) struct Files<D: Dialer> {
    runtime: Handle,
    browse: Arc<D::Wire>,
    pool: Arc<Pool<D>>,
}

impl<D: Dialer> Files<D> {
    pub(crate) fn new(runtime: Handle, browse: D::Wire, dialer: D) -> Self {
        Self {
            runtime,
            browse: Arc::new(browse),
            pool: Arc::new(Pool::new(dialer)),
        }
    }

    /// Runs `work` with the browsing connection.
    fn browsing<T: Send + 'static, F>(&self, work: impl FnOnce(Arc<D::Wire>) -> F) -> Pending<T>
    where
        F: Future<Output = Result<T, RemoteError>> + Send + 'static,
    {
        run(&self.runtime, work(Arc::clone(&self.browse)))
    }
}

impl<D: Dialer> RemoteFs for Files<D> {
    fn home(&self) -> Pending<RemotePath> {
        self.browsing(|wire| async move { wire.home().await })
    }

    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>> {
        self.browsing(|wire| async move { wire.list(&folder).await })
    }

    fn is_linked_folder(&self, folder: RemotePath) -> Pending<bool> {
        self.browsing(|wire| async move { wire.is_linked_folder(&folder).await })
    }

    fn make_folder(&self, folder: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::make_folders(wire.as_ref(), &folder).await })
    }

    fn rename(&self, from: RemotePath, to: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::rename_new(wire.as_ref(), &from, &to).await })
    }

    fn delete(&self, path: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::remove(wire.as_ref(), &path).await })
    }

    fn set_permissions(&self, job: ModeJob, run: Arc<ModeRun>) -> Pending<ModeReport> {
        self.browsing(|wire| async move { chmod::change_modes(wire.as_ref(), &job, &run).await })
    }

    fn transfer(&self, job: Job, control: Arc<Control>) -> Pending<Receipt> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            transfer::transfer(&pool, job, &control).await
        })
    }
    fn shell(&self, size: TerminalSize, folder: Option<RemotePath>) -> Pending<Shell> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            pool.dialer().shell(size, folder).await
        })
    }
}

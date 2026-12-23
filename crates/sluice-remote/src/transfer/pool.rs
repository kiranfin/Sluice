//! The connections transfers use, apart from the one for browsing.

use std::sync::{Mutex, PoisonError};

use sluice_core::PARALLEL_TRANSFERS;
use tokio::sync::{Semaphore, SemaphorePermit};

use crate::{
    RemoteError,
    wire::{Dialer, Wire},
};

/// Up to [`PARALLEL_TRANSFERS`] connections, opened when first needed and then kept.
pub(crate) struct Pool<D: Dialer> {
    dialer: D,
    turns: Semaphore,
    idle: Mutex<Vec<D::Wire>>,
}

impl<D: Dialer> Pool<D> {
    pub(crate) fn new(dialer: D) -> Self {
        Self {
            dialer,
            turns: Semaphore::new(PARALLEL_TRANSFERS),
            idle: Mutex::default(),
        }
    }

    /// Opens further connections, also for what is not a transfer.
    pub(crate) fn dialer(&self) -> &D {
        &self.dialer
    }

    /// Waits until a transfer may run. First come, first served.
    pub(crate) async fn turn(&self) -> Result<SemaphorePermit<'_>, RemoteError> {
        self.turns
            .acquire()
            .await
            .map_err(|_| RemoteError::Disconnected)
    }

    /// An open connection, a new one if none is idle.
    pub(crate) async fn take(&self) -> Result<D::Wire, RemoteError> {
        while let Some(wire) = self.pop() {
            if wire.is_alive() {
                return Ok(wire);
            }
        }
        self.dialer.dial().await
    }

    /// Keeps a healthy connection for the next transfer.
    pub(crate) fn give_back(&self, wire: D::Wire) {
        if wire.is_alive() {
            self.lock().push(wire);
        }
    }

    fn pop(&self) -> Option<D::Wire> {
        self.lock().pop()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<D::Wire>> {
        // The list stays usable whatever happened to a thread that held it.
        self.idle.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

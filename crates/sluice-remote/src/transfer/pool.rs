//! The connections transfers use, apart from the one for browsing.

use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicUsize, Ordering},
};

use sluice_core::PARALLEL_TRANSFERS;
use tokio::sync::{Notify, RwLock, Semaphore, SemaphorePermit};

use super::way::Way;
use crate::{
    RemoteError,
    wire::{Dialer, Wire},
};

/// Up to [`PARALLEL_TRANSFERS`] connections, opened when first needed and then kept.
pub(crate) struct Pool<D: Dialer> {
    way: Way<D>,
    turns: Semaphore,
    idle: Mutex<Vec<D::Wire>>,
    /// How many connections are on loan.
    out: AtomicUsize,
    /// Wakes whoever waits for one of those.
    freed: Notify,
    /// Held shared while a connection is being opened, so that one that found no room can
    /// wait until the others are either there or not.
    opening: RwLock<()>,
}

/// A connection on loan from the pool.
pub(crate) struct Loan<'a, W> {
    pub(crate) wire: W,
    _count: Count<'a>,
}

/// Counts a loan as long as it lives, whatever happens to it.
struct Count<'a> {
    out: &'a AtomicUsize,
    freed: &'a Notify,
}

impl Drop for Count<'_> {
    fn drop(&mut self) {
        self.out.fetch_sub(1, Ordering::SeqCst);
        self.freed.notify_waiters();
    }
}

impl<D: Dialer> Pool<D> {
    pub(crate) fn new(dialer: D) -> Self {
        Self {
            way: Way::new(dialer),
            turns: Semaphore::new(PARALLEL_TRANSFERS),
            idle: Mutex::default(),
            out: AtomicUsize::new(0),
            freed: Notify::new(),
            opening: RwLock::new(()),
        }
    }

    /// Opens further connections, also for what is not a transfer.
    pub(crate) fn dialer(&self) -> Arc<D> {
        self.way.dialer()
    }

    /// Whether only a new login of the user opens further connections.
    pub(crate) fn is_lost(&self) -> bool {
        self.way.is_lost()
    }

    /// Waits for that login. Fails if the next one leads somewhere else.
    pub(super) async fn renewed(&self) -> Result<(), RemoteError> {
        self.way.renewed().await
    }

    /// Goes on with the login of a newer pool, if that leads to the same account.
    pub(crate) fn take_over(&self, newer: &Self) {
        if self.way.take_over(&newer.dialer()) {
            // What is idle belongs to the login before.
            self.drop_idle();
        }
    }

    /// The newer login is of another kind altogether.
    pub(crate) fn leave(&self) {
        self.way.leave();
    }

    /// Waits until one of the places for a transfer is free. First come, first served.
    pub(super) async fn place(&self) -> Result<SemaphorePermit<'_>, RemoteError> {
        self.turns
            .acquire()
            .await
            .map_err(|_| RemoteError::Disconnected)
    }

    /// An open connection, a new one if none is idle. Where the server allows no further
    /// session on a shared connection, this waits for one that is on loan.
    pub(crate) async fn take(&self) -> Result<Loan<'_, D::Wire>, RemoteError> {
        loop {
            // Listens before looking, so that no return goes unnoticed.
            let mut freed = std::pin::pin!(self.freed.notified());
            freed.as_mut().enable();
            while let Some(wire) = self.pop() {
                if wire.is_alive() {
                    return Ok(self.lend(wire));
                }
            }
            let opened = self.open().await;
            if !matches!(opened, Err(RemoteError::NoChannel)) || !self.may_get_one().await {
                return opened;
            }
            freed.await;
        }
    }

    async fn open(&self) -> Result<Loan<'_, D::Wire>, RemoteError> {
        let _opening = self.opening.read().await;
        // Counted before the lock is let go, see `may_get_one`.
        self.dialer().dial().await.map(|wire| self.lend(wire))
    }

    /// Whether another transfer holds a connection that it will give back.
    async fn may_get_one(&self) -> bool {
        // Waits for those that are still being opened.
        drop(self.opening.write().await);
        self.out.load(Ordering::SeqCst) > 0 || !self.lock().is_empty()
    }

    /// Keeps a healthy connection for the next transfer.
    pub(crate) fn give_back(&self, loan: Loan<'_, D::Wire>) {
        let Loan {
            wire,
            _count: count,
        } = loan;
        if wire.is_alive() {
            self.lock().push(wire);
        }
        // Only now, so that whoever is woken finds it.
        drop(count);
    }

    /// Closes what nobody uses, to make room for another kind of session.
    pub(crate) fn drop_idle(&self) {
        self.lock().clear();
    }

    fn lend(&self, wire: D::Wire) -> Loan<'_, D::Wire> {
        self.out.fetch_add(1, Ordering::SeqCst);
        Loan {
            wire,
            _count: Count {
                out: &self.out,
                freed: &self.freed,
            },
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

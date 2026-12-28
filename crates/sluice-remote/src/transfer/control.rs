//! The line between a running transfer and whoever watches it.

use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use tokio::sync::watch;

use crate::RemoteError;

/// Where a transfer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Another transfer has to finish first.
    Waiting,
    /// Bytes are moving.
    Running,
    /// The connection was lost and a new attempt comes shortly.
    Retrying,
    /// The connection was lost and only the user can log in again.
    AwaitingLogin,
}

/// Shared between the transfer and the app: progress one way, cancelling the other.
#[derive(Debug)]
pub struct Control {
    done: AtomicU64,
    total: AtomicU64,
    moved: AtomicU64,
    phase: AtomicU8,
    cancelled: watch::Sender<bool>,
    /// Whether a lost login is waited for, or ends the transfer.
    patient: bool,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            moved: AtomicU64::new(0),
            phase: AtomicU8::new(Phase::Waiting as u8),
            cancelled: watch::Sender::new(false),
            patient: false,
        }
    }
}

impl Control {
    /// For a transfer that stays in a list where the user sees it wait and can stop it.
    /// Others fail when the login is lost.
    #[must_use]
    pub fn patient() -> Self {
        Self {
            patient: true,
            ..Self::default()
        }
    }

    /// Whether it was made by [`Self::patient`].
    #[must_use]
    pub fn is_patient(&self) -> bool {
        self.patient
    }

    /// Stops the transfer at its next step.
    pub fn cancel(&self) {
        self.cancelled.send_replace(true);
    }

    /// Whether [`Self::cancel`] was called.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        *self.cancelled.borrow()
    }

    /// Bytes copied so far and bytes in all; both zero before it starts.
    #[must_use]
    pub fn progress(&self) -> (u64, u64) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }

    /// Bytes really copied, over all attempts. [`Self::progress`] jumps when a transfer
    /// resumes, so it says nothing about the speed.
    #[must_use]
    pub fn moved(&self) -> u64 {
        self.moved.load(Ordering::Relaxed)
    }

    /// Where the transfer stands.
    #[must_use]
    pub fn phase(&self) -> Phase {
        match self.phase.load(Ordering::Relaxed) {
            1 => Phase::Running,
            2 => Phase::Retrying,
            3 => Phase::AwaitingLogin,
            _ => Phase::Waiting,
        }
    }

    /// Says where the transfer stands. For whoever implements a transfer, a test double
    /// included.
    pub fn enter(&self, phase: Phase) {
        self.phase.store(phase as u8, Ordering::Relaxed);
    }

    /// A new attempt that continues at `done`. For whoever implements a transfer, like
    /// [`Self::enter`].
    pub fn start(&self, done: u64, total: u64) {
        self.total.store(total, Ordering::Relaxed);
        self.done.store(done, Ordering::Relaxed);
    }

    /// Counts bytes that were copied. For whoever implements a transfer, like
    /// [`Self::enter`].
    pub fn advance(&self, bytes: usize) {
        self.done.fetch_add(bytes as u64, Ordering::Relaxed);
        self.moved.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    /// Runs `work` unless the user cancels first.
    pub(crate) async fn guard<T>(&self, work: impl Future<Output = T>) -> Result<T, RemoteError> {
        let mut cancelled = self.cancelled.subscribe();
        tokio::select! {
            biased;
            // The sender lives in `self`, so waiting cannot fail.
            _ = cancelled.wait_for(|yes| *yes) => Err(RemoteError::Cancelled),
            result = work => Ok(result),
        }
    }
}

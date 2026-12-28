//! The connection for browsing. It is opened anew once it is gone, so that a lost
//! connection does not leave the lists dead until the user connects again. Nothing that
//! failed is asked again by itself.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use tokio::sync::Mutex;

use crate::{
    RemoteError,
    wire::{Dialer, Wire},
};

pub(crate) struct Browse<W> {
    current: Mutex<Arc<W>>,
    /// A request on it got no answer, so it is not asked again.
    stale: AtomicBool,
}

impl<W: Wire> Browse<W> {
    pub(crate) fn new(wire: W) -> Self {
        Self {
            current: Mutex::new(Arc::new(wire)),
            stale: AtomicBool::new(false),
        }
    }

    /// The connection to ask, a new one from `dialer` where the last is gone.
    pub(crate) async fn wire<D: Dialer<Wire = W>>(
        &self,
        dialer: &D,
    ) -> Result<Arc<W>, RemoteError> {
        // Held while dialing, so that all who wait get the same new one.
        let mut current = self.current.lock().await;
        if !current.is_alive() || self.stale.load(Ordering::Acquire) {
            *current = Arc::new(dialer.dial().await?);
            self.stale.store(false, Ordering::Release);
        }
        Ok(Arc::clone(&current))
    }

    /// Takes in that `used` did not answer. Where it has been replaced, nothing changes.
    pub(crate) fn lost(&self, used: &Arc<W>) {
        // Taken while somebody dials, which replaces it anyway.
        if let Ok(current) = self.current.try_lock()
            && Arc::ptr_eq(&current, used)
        {
            self.stale.store(true, Ordering::Release);
        }
    }
}

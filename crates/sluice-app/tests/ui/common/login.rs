//! The login behind a connection of the fake server, which a test can take away.

use std::{
    future::poll_fn,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Poll, Waker},
};

use sluice_remote::{Control, Phase, RemoteError};

use super::server::FakeServer;

/// One login, to one account.
pub struct FakeLogin {
    account: String,
    /// How many logins the server had dropped when this one was made.
    since: AtomicUsize,
    elsewhere: AtomicBool,
    waiting: Mutex<Vec<Waker>>,
}

impl FakeLogin {
    pub fn new(account: String, server: &FakeServer) -> Self {
        Self {
            account,
            since: AtomicUsize::new(server.drops.load(Ordering::SeqCst)),
            elsewhere: AtomicBool::new(false),
            waiting: Mutex::default(),
        }
    }

    pub fn is_lost(&self, server: &FakeServer) -> bool {
        self.elsewhere.load(Ordering::SeqCst)
            || server.drops.load(Ordering::SeqCst) > self.since.load(Ordering::SeqCst)
    }

    /// Goes on with the newer login, or gives up if that is for another account.
    pub fn take_over(&self, newer: &Self, server: &FakeServer) {
        if newer.account == self.account {
            let since = newer.since.load(Ordering::SeqCst);
            self.since.store(since, Ordering::SeqCst);
            self.elsewhere.store(false, Ordering::SeqCst);
        } else if self.is_lost(server) {
            self.elsewhere.store(true, Ordering::SeqCst);
        }
        self.waiting.lock().unwrap().drain(..).for_each(Waker::wake);
    }

    /// Stops a patient transfer while the login is gone, as the real one does.
    pub async fn wait(
        self: Arc<Self>,
        server: &FakeServer,
        control: &Control,
    ) -> Result<(), RemoteError> {
        if !control.is_patient() || !self.is_lost(server) {
            return Ok(());
        }
        control.enter(Phase::AwaitingLogin);
        poll_fn(|context| {
            if self.elsewhere.load(Ordering::SeqCst) {
                return Poll::Ready(Err(RemoteError::ServerChanged));
            }
            if !self.is_lost(server) {
                return Poll::Ready(Ok(()));
            }
            self.waiting.lock().unwrap().push(context.waker().clone());
            Poll::Pending
        })
        .await?;
        control.enter(Phase::Running);
        Ok(())
    }
}

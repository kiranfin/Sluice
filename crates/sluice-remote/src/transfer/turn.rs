//! The place of one transfer among those that may run.

use tokio::sync::SemaphorePermit;

use super::{Control, Phase, Pool};
use crate::{RemoteError, wire::Dialer};

pub(super) struct Turn<'a, D: Dialer> {
    pool: &'a Pool<D>,
    held: Option<SemaphorePermit<'a>>,
}

impl<'a, D: Dialer> Turn<'a, D> {
    pub(super) fn new(pool: &'a Pool<D>) -> Self {
        Self { pool, held: None }
    }

    /// Returns once the transfer may run: it has one of the places, and the login stands.
    /// While it waits for a login, others may have its place, so that all of them can say
    /// what they wait for.
    pub(super) async fn wait(&mut self, control: &Control) -> Result<(), RemoteError> {
        loop {
            if control.is_patient() && self.pool.is_lost() {
                self.held = None;
                control.enter(Phase::AwaitingLogin);
                control.guard(self.pool.renewed()).await??;
                control.enter(Phase::Waiting);
            } else if self.held.is_some() {
                control.enter(Phase::Running);
                return Ok(());
            } else {
                self.held = Some(control.guard(self.pool.place()).await??);
            }
        }
    }
}

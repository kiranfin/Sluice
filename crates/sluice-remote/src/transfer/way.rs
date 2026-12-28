//! Which login the connections of a pool come from. Where only the user can log in again, a
//! later login to the same account takes over.

use std::sync::Arc;

use tokio::sync::watch;

use crate::{RemoteError, wire::Dialer};

struct Login<D> {
    dialer: Arc<D>,
    /// The next login led somewhere else, so this one is not renewed.
    elsewhere: bool,
}

/// The dialer in use, which a later one can replace.
pub(super) struct Way<D> {
    login: watch::Sender<Login<D>>,
}

impl<D: Dialer> Way<D> {
    pub(super) fn new(dialer: D) -> Self {
        let login = Login {
            dialer: Arc::new(dialer),
            elsewhere: false,
        };
        Self {
            login: watch::Sender::new(login),
        }
    }

    pub(super) fn dialer(&self) -> Arc<D> {
        Arc::clone(&self.login.borrow().dialer)
    }

    /// Whether nothing works until the user has logged in again.
    pub(super) fn is_lost(&self) -> bool {
        let login = self.login.borrow();
        login.elsewhere || login.dialer.is_lost()
    }

    /// Waits for a login that takes over. Fails if the next one leads somewhere else.
    pub(super) async fn renewed(&self) -> Result<(), RemoteError> {
        let mut login = self.login.subscribe();
        let renewed = login.wait_for(|login| login.elsewhere || !login.dialer.is_lost());
        // The sender lives in `self`, so waiting cannot fail.
        let renewed = renewed.await.map_err(|_| RemoteError::Disconnected)?;
        if renewed.elsewhere {
            return Err(RemoteError::ServerChanged);
        }
        Ok(())
    }

    /// Goes on with `newer`, if it leads to the same account. Returns whether anything
    /// changed.
    pub(super) fn take_over(&self, newer: &Arc<D>) -> bool {
        self.login.send_if_modified(|login| {
            if !login.dialer.same_account(newer) {
                return give_up(login);
            }
            let known = Arc::ptr_eq(&login.dialer, newer) && !login.elsewhere;
            if known || newer.is_lost() {
                return false;
            }
            *login = Login {
                dialer: Arc::clone(newer),
                elsewhere: false,
            };
            true
        })
    }

    /// The next login is of another kind altogether.
    pub(super) fn leave(&self) {
        self.login.send_if_modified(give_up);
    }
}

/// Whoever waits for this login is told that it will not come. A login that still works is
/// left as it is.
fn give_up<D: Dialer>(login: &mut Login<D>) -> bool {
    let lost = login.dialer.is_lost();
    login.elsewhere |= lost;
    lost
}

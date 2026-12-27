//! Transfers whose connection is gone although only the user can open the next one.

use std::{sync::Arc, time::Instant};

use gpui_kit::{Context, EventEmitter};
use sluice_core::ServerId;
use sluice_remote::RemoteFs;

use super::{TransferItem, Transfers};
use crate::strings;

/// The user asks to log in again, so that the transfers of this server go on.
pub struct LoginWanted(pub ServerId);

impl EventEmitter<LoginWanted> for Transfers {}

impl Transfers {
    /// How many wait for a new login.
    #[must_use]
    pub fn awaiting_login(&self) -> usize {
        self.waiting_for_login().count()
    }

    /// The server of the oldest of those.
    #[must_use]
    pub fn login_needed(&self) -> Option<&ServerId> {
        self.waiting_for_login().next().map(|item| &item.server)
    }

    /// Asks whoever opens connections to log in to the server of the entry `id`.
    pub fn want_login(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.item(id) {
            let server = item.server.clone();
            cx.emit(LoginWanted(server));
        }
    }

    /// Hands a connection of `server` to the transfers of that server, so that those which
    /// wait for a login go on with it.
    pub fn adopt(&self, server: &ServerId, files: &Arc<dyn RemoteFs>) {
        for item in self.items.iter().filter(|item| item.server == *server) {
            if !Arc::ptr_eq(&item.files, files) {
                item.files.adopt(files.as_ref());
            }
        }
    }

    /// Gives up on those of a server that is not saved any more.
    pub fn abandon_logins(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self
            .waiting_for_login()
            .filter(|item| item.server == *server)
            .map(|item| item.id)
            .collect();
        for id in ids {
            if let Some(item) = self.item(id) {
                item.give_up(strings::SERVER_GONE.get());
            }
        }
        cx.notify();
    }

    /// Tells once that all that is left waits for a login. Returns whether the screen has
    /// to be drawn again, which a queue that only waits does not.
    pub(super) fn watch_stall(&mut self, now: Instant, cx: &mut Context<Self>) -> bool {
        let waiting = self.awaiting_login();
        let stalled = waiting > 0 && waiting == self.active();
        let Some(mut batch) = self.batch.take() else {
            return true;
        };
        let was = batch.stall(stalled);
        if stalled && !was {
            cx.emit(batch.summary(now, self.waiting_for_login()));
        }
        self.batch = Some(batch);
        !(was && stalled)
    }

    fn waiting_for_login(&self) -> impl Iterator<Item = &TransferItem> {
        self.items.iter().filter(|item| item.awaits_login())
    }
}

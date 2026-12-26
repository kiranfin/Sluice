//! Logging in again for the transfers that wait for it.

use gpui_kit::{Context, Entity, Window};
use sluice_core::ServerId;

use super::Shell;
use crate::model::{LoginWanted, Phase, Session, Transfers};

impl Shell {
    /// Answers the "Anmelden" buttons of the list.
    pub(super) fn follow_login_wishes(
        transfers: &Entity<Transfers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(
            transfers,
            window,
            |this, _, wanted: &LoginWanted, window, cx| this.log_in_again(&wanted.0, window, cx),
        )
        .detach();
    }

    /// Lets what waits for a login of this tab's server go on.
    pub(super) fn hand_over_login(&mut self, session: &Entity<Session>, cx: &mut Context<Self>) {
        let session = session.read(cx);
        let (Phase::Connected(files), Some(server)) = (session.phase(), session.chosen()) else {
            return;
        };
        let (files, server) = (files.clone(), server.clone());
        self.transfers.read(cx).adopt(&server, &files);
    }

    /// Connects `server` so that its transfers go on: with a tab that is logged in already,
    /// else in the tab that has it, else in a new one.
    pub(super) fn log_in_again(
        &mut self,
        server: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.catalog.read(cx).server(server).is_none() {
            return self.transfers.update(cx, |transfers, cx| {
                transfers.abandon_logins(server, cx);
            });
        }
        let logged_in = self.tabs.list.iter().find(|tab| {
            let session = tab.session.read(cx);
            session.chosen() == Some(server) && session.is_live()
        });
        if let Some(session) = logged_in.map(|tab| tab.session.clone()) {
            return self.hand_over_login(&session, cx);
        }
        self.connect(server.clone(), false, window, cx);
        // A tab that only looks connected counts as open, so it is told to connect again.
        let session = self.tabs.front().session.clone();
        let front = session.read(cx);
        let stale = matches!(front.phase(), Phase::Connected(_)) && !front.is_live();
        if stale {
            session.update(cx, |session, cx| session.connect(server.clone(), cx));
        }
    }
}

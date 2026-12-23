//! Opening servers in tabs, and leaving them.

use gpui_kit::{Context, Window};
use sluice_core::ServerId;

use super::{Page, Shell};
use crate::{
    model::{Destination, Occupant, Phase, Session, destination},
    views::files::Files,
};

impl Shell {
    /// Opens a server: in the tab that has it, else in the front one if that is free, else
    /// in a new one. `own_tab` asks for a new one in any case.
    pub(super) fn connect(
        &mut self,
        id: ServerId,
        own_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page = Page::Files;
        let tabs: Vec<_> = self
            .tabs
            .list
            .iter()
            .map(|tab| {
                let session = tab.session.read(cx);
                Occupant {
                    server: session.chosen(),
                    busy: session.is_busy(),
                }
            })
            .collect();
        match destination(&tabs, self.tabs.front, &id, own_tab) {
            Destination::Tab(index) => self.show_tab(index, window, cx),
            Destination::New => self.add_tab(None, window, cx),
        }
        let tab = self.tabs.front();
        let session = tab.session.read(cx);
        let same = session.chosen() == Some(&id);
        // A server that is open or on its way is only brought to the front.
        if !(same && session.is_busy()) {
            if !same {
                tab.files.update(cx, Files::reset);
            }
            tab.session
                .update(cx, |session, cx| session.connect(id, cx));
        }
        cx.notify();
    }

    /// A second tab of the same server, in the same folders.
    pub(super) fn duplicate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.show_tab(index, window, cx);
        let tab = self.tabs.front();
        let session = tab.session.read(cx);
        let Some(server) = session.chosen().cloned() else {
            return;
        };
        let live = matches!(session.phase(), Phase::Connected(_));
        let folders = tab.files.read(cx).folders(cx);
        self.add_tab(Some(server.clone()), window, cx);
        if live {
            let tab = self.tabs.front();
            tab.files.update(cx, |files, _| files.resume_at(folders));
            tab.session
                .update(cx, |session, cx| session.connect(server, cx));
        }
    }

    /// Gives up on the server of a tab.
    pub(super) fn disconnect_tab(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(index) = self.tabs.position(id) {
            let session = &self.tabs.list[index].session;
            session.update(cx, Session::disconnect);
        }
        cx.notify();
    }
}

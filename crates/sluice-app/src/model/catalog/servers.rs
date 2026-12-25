//! The saved servers.

use gpui_kit::Context;
use sluice_core::{ServerId, ServerProfile};

use super::{Catalog, SERVERS};

impl Catalog {
    /// The saved servers in the order they were added.
    #[must_use]
    pub fn servers(&self) -> &[ServerProfile] {
        &self.servers
    }

    /// One saved server, also one that another instance has removed meanwhile.
    #[must_use]
    pub fn server(&self, id: &ServerId) -> Option<&ServerProfile> {
        let mut known = self.servers.iter().chain(&self.elsewhere);
        known.find(|server| server.id == *id)
    }

    /// Adds `server` or replaces the one with the same id.
    pub fn save_server(&mut self, server: &ServerProfile, cx: &mut Context<Self>) {
        self.put_server(server, None, cx);
    }

    /// Saves what a form that was filled with `shown` has become. Folders that were linked
    /// or bookmarked since then stay.
    pub fn save_edited(
        &mut self,
        server: &ServerProfile,
        shown: &ServerProfile,
        cx: &mut Context<Self>,
    ) {
        self.put_server(server, Some(shown), cx);
    }

    fn put_server(
        &mut self,
        server: &ServerProfile,
        shown: Option<&ServerProfile>,
        cx: &mut Context<Self>,
    ) {
        let change = |servers: &mut Vec<ServerProfile>| {
            let same = servers.iter_mut().find(|known| known.id == server.id);
            match same {
                Some(known) => {
                    let mut next = server.clone();
                    next.last_connected = known.last_connected.max(server.last_connected);
                    if let Some(shown) = shown {
                        next.keep_added(shown, known);
                    }
                    *known = next;
                }
                None => servers.push(server.clone()),
            }
        };
        self.change_servers(change, cx);
    }

    /// Changes one server, if it is still saved.
    pub fn change_server(
        &mut self,
        id: &ServerId,
        change: impl Fn(&mut ServerProfile),
        cx: &mut Context<Self>,
    ) {
        let change = |servers: &mut Vec<ServerProfile>| {
            if let Some(server) = servers.iter_mut().find(|server| server.id == *id) {
                change(server);
            }
        };
        self.change_servers(change, cx);
    }

    /// Forgets a server.
    pub fn remove_server(&mut self, id: &ServerId, cx: &mut Context<Self>) {
        self.elsewhere.retain(|server| server.id != *id);
        let change = |servers: &mut Vec<ServerProfile>| servers.retain(|server| server.id != *id);
        self.change_servers(change, cx);
    }

    /// Records a successful login.
    pub fn touch(&mut self, id: &ServerId, now: i64, cx: &mut Context<Self>) {
        self.change_server(id, |server| server.last_connected = Some(now), cx);
    }

    /// Makes `change` here and in the file, which may hold what another instance did.
    fn change_servers(&mut self, change: impl Fn(&mut Vec<ServerProfile>), cx: &mut Context<Self>) {
        change(&mut self.servers);
        if let Some(saved) = self.update(SERVERS, &change) {
            self.adopt_servers(saved);
        }
        cx.notify();
    }

    /// Takes over the list of the file, keeping what is gone from it for who still has it.
    pub(super) fn adopt_servers(&mut self, saved: Vec<ServerProfile>) {
        let listed = |id: &ServerId| saved.iter().any(|server| server.id == *id);
        let gone = self.servers.drain(..).filter(|server| !listed(&server.id));
        self.elsewhere.extend(gone);
        self.elsewhere.retain(|server| !listed(&server.id));
        self.servers = saved;
    }
}

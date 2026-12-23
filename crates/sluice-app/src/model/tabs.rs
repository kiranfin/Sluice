//! The rules of the tabs: which one a server opens in, where the front goes when one is
//! closed, and what is remembered for the next start.

use serde::{Deserialize, Serialize};
use sluice_core::ServerId;

/// What one tab holds, as far as choosing a tab is concerned.
#[derive(Debug, Clone, Copy)]
pub struct Occupant<'a> {
    /// The chosen server.
    pub server: Option<&'a ServerId>,
    /// Connected, or on the way there.
    pub busy: bool,
}

/// Where a server is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// The tab at this position.
    Tab(usize),
    /// A new one behind the front tab.
    New,
}

/// The tab that already has `server`, else the front one if nothing is going on there, else
/// a new one. `own_tab` asks for a new one in any case.
#[must_use]
pub fn destination(
    tabs: &[Occupant],
    front: usize,
    server: &ServerId,
    own_tab: bool,
) -> Destination {
    if own_tab {
        return Destination::New;
    }
    let holds = |tab: &Occupant| tab.server == Some(server);
    if tabs.get(front).is_some_and(holds) {
        return Destination::Tab(front);
    }
    if let Some(open) = tabs.iter().position(holds) {
        return Destination::Tab(open);
    }
    match tabs.get(front) {
        Some(tab) if !tab.busy => Destination::Tab(front),
        _ => Destination::New,
    }
}

/// The front position after the tab at `closed` is gone and `left` tabs remain.
#[must_use]
pub fn front_after_close(front: usize, closed: usize, left: usize) -> usize {
    let front = if closed < front { front - 1 } else { front };
    front.min(left.saturating_sub(1))
}

/// The tabs as they are written to disk: servers only, never anything to log in with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTabs {
    /// The server of each tab from left to right; `None` for an empty one.
    pub servers: Vec<Option<ServerId>>,
    /// The position of the tab that was on screen.
    pub front: usize,
}

impl SavedTabs {
    /// The tabs to open again, without those of servers that are not `known` any more.
    /// There is always at least one.
    #[must_use]
    pub fn restore(&self, known: impl Fn(&ServerId) -> bool) -> Self {
        let kept = |server: &Option<ServerId>| server.as_ref().is_none_or(&known);
        let before = self.servers.iter().take(self.front);
        let front = before.filter(|server| kept(server)).count();
        let mut servers: Vec<_> = self.servers.iter().filter(|s| kept(s)).cloned().collect();
        if servers.is_empty() {
            servers.push(None);
        }
        let front = front.min(servers.len() - 1);
        Self { servers, front }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> ServerId {
        ServerId(name.into())
    }

    fn pick(tabs: &[(Option<&str>, bool)], front: usize, server: &str) -> Destination {
        let ids: Vec<_> = tabs.iter().map(|(name, _)| name.map(id)).collect();
        let tabs: Vec<_> = tabs
            .iter()
            .zip(&ids)
            .map(|((_, busy), server)| Occupant {
                server: server.as_ref(),
                busy: *busy,
            })
            .collect();
        destination(&tabs, front, &id(server), false)
    }

    #[test]
    fn an_open_server_is_shown_instead_of_opened_again() {
        let tabs = [(Some("web"), true), (Some("db"), true), (Some("web"), true)];
        assert_eq!(pick(&tabs, 1, "web"), Destination::Tab(0));
        assert_eq!(pick(&tabs, 2, "web"), Destination::Tab(2));
    }

    #[test]
    fn a_free_front_tab_is_used_and_a_busy_one_is_not() {
        assert_eq!(pick(&[(None, false)], 0, "web"), Destination::Tab(0));
        assert_eq!(pick(&[(Some("db"), false)], 0, "web"), Destination::Tab(0));
        assert_eq!(pick(&[(Some("db"), true)], 0, "web"), Destination::New);
    }

    #[test]
    fn a_tab_of_its_own_is_always_new() {
        let web = id("web");
        let tabs = [Occupant {
            server: Some(&web),
            busy: false,
        }];
        assert_eq!(destination(&tabs, 0, &web, true), Destination::New);
    }

    #[test]
    fn closing_keeps_the_front_tab_or_takes_its_neighbour() {
        assert_eq!(front_after_close(2, 0, 2), 1);
        assert_eq!(front_after_close(0, 1, 2), 0);
        assert_eq!(front_after_close(1, 1, 2), 1);
        assert_eq!(front_after_close(2, 2, 2), 1);
    }

    #[test]
    fn tabs_of_removed_servers_are_not_restored() {
        let saved = SavedTabs {
            servers: vec![Some(id("gone")), Some(id("web")), None],
            front: 2,
        };
        let restored = saved.restore(|server| *server == id("web"));
        assert_eq!(restored.servers, vec![Some(id("web")), None]);
        assert_eq!(restored.front, 1);

        let nothing = SavedTabs::default().restore(|_| true);
        assert_eq!(nothing.servers, vec![None]);
    }
}

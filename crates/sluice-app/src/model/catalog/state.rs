//! Settings, open tabs and what transfers left behind. What changes many times in a row is
//! collected and written once, shortly after.

use std::time::Duration;

use gpui_kit::Context;
use sluice_core::{RemotePath, ServerId, Settings, Stamp, Synced};

use super::{Catalog, SERVERS, SETTINGS, SYNCED, TABS};
use crate::model::SavedTabs;

/// How long changes are collected, so that many small files or a dragged divider do not
/// rewrite a whole file every time.
const WRITE_DELAY: Duration = Duration::from_millis(500);

/// A change that waits to be written. It has to set values, so that it can be made again.
pub(super) type Change<T> = Box<dyn Fn(&mut T)>;

/// A finished transfer that waits to be written.
pub(super) struct Recorded {
    server: ServerId,
    path: RemotePath,
    local: Stamp,
    remote: Stamp,
}

impl Recorded {
    /// Returns whether that changed anything.
    fn add_to(&self, synced: &mut Synced) -> bool {
        synced.record(&self.server, &self.path, self.local, self.remote)
    }
}

impl Catalog {
    /// The current settings.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Changes and saves the settings. `change` has to set values rather than turn them
    /// around, because it is made to the file too.
    pub fn change_settings(&mut self, change: impl Fn(&mut Settings), cx: &mut Context<Self>) {
        let unsaved = std::mem::take(&mut self.unsaved_settings);
        self.write_settings(|settings| {
            for earlier in &unsaved {
                earlier(settings);
            }
            change(settings);
        });
        cx.notify();
    }

    /// Changes the settings now and saves them shortly after, for what changes with every
    /// move of the pointer.
    pub fn drag_settings(
        &mut self,
        change: impl Fn(&mut Settings) + 'static,
        cx: &mut Context<Self>,
    ) {
        change(&mut self.settings);
        if self.unsaved_settings.is_empty() {
            Self::write_later(cx);
        }
        self.unsaved_settings.push(Box::new(change));
        cx.notify();
    }

    /// What earlier transfers left behind, for comparing.
    #[must_use]
    pub fn synced(&self) -> &Synced {
        &self.synced
    }

    /// Records a finished transfer, for servers that do not keep file times.
    pub fn record_transfer(
        &mut self,
        server: &ServerId,
        path: &RemotePath,
        (local, remote): (Stamp, Stamp),
        cx: &mut Context<Self>,
    ) {
        let recorded = Recorded {
            server: server.clone(),
            path: path.clone(),
            local,
            remote,
        };
        if recorded.add_to(&mut self.synced) {
            cx.notify();
        }
        if self.unsaved_synced.is_empty() {
            Self::write_later(cx);
        }
        self.unsaved_synced.push(recorded);
    }

    /// The tabs that were open last.
    #[must_use]
    pub fn tabs(&self) -> &SavedTabs {
        &self.tabs
    }

    /// Remembers the open tabs; with several instances the last one wins. Views are only told
    /// when that fails, so that they can call this whenever something may have changed.
    pub fn save_tabs(&mut self, tabs: SavedTabs, cx: &mut Context<Self>) {
        // Without the server list every tab would look like one of a removed server.
        if tabs == self.tabs || self.damaged.contains(&SERVERS) {
            return;
        }
        self.tabs = tabs.clone();
        if self.update(TABS, |saved| *saved = tabs).is_none() {
            cx.notify();
        }
    }

    pub(super) fn adopt_settings(&mut self, mut saved: Settings) {
        for change in &self.unsaved_settings {
            change(&mut saved);
        }
        self.settings = saved;
    }

    pub(super) fn adopt_synced(&mut self, mut saved: Synced) {
        for recorded in &self.unsaved_synced {
            recorded.add_to(&mut saved);
        }
        self.synced = saved;
    }

    fn write_settings(&mut self, change: impl Fn(&mut Settings)) {
        change(&mut self.settings);
        if let Some(saved) = self.update(SETTINGS, &change) {
            self.settings = saved;
        }
    }

    fn write_later(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WRITE_DELAY).await;
            // The catalog is gone when the window closes; then the change is lost, which
            // costs a size the user dragged or a mark that says "changed".
            this.update(cx, Self::write_collected).ok();
        })
        .detach();
    }

    fn write_collected(&mut self, cx: &mut Context<Self>) {
        let settings = std::mem::take(&mut self.unsaved_settings);
        if !settings.is_empty() {
            self.write_settings(|saved| {
                for change in &settings {
                    change(saved);
                }
            });
        }
        let synced = std::mem::take(&mut self.unsaved_synced);
        if !synced.is_empty() {
            let add = |saved: &mut Synced| {
                for recorded in &synced {
                    recorded.add_to(saved);
                }
            };
            if let Some(saved) = self.update(SYNCED, add) {
                self.synced = saved;
            }
        }
        cx.notify();
    }
}

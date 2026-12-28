//! The saved servers, trusted keys and settings, and their files. Several instances of Sluice
//! may share them, so every change is made to what is on disk at that moment.

mod hosts;
mod schemes;
mod servers;
mod state;
mod versions;

#[cfg(test)]
mod tests;

use gpui_kit::{Context, SharedString};
use serde::{Serialize, de::DeserializeOwned};
use sluice_core::{
    LanguageChoice, ServerProfile, Settings, Store, StoreError, Synced, WindowPlace,
};

use self::state::{Change, Recorded};
use super::SavedTabs;
use crate::{strings, theme::OwnSchemes};

const SERVERS: &str = "servers.json";
const KNOWN_HOSTS: &str = "known_hosts.json";
const SETTINGS: &str = "settings.json";
const SYNCED: &str = "synced.json";
const TABS: &str = "tabs.json";

/// Everything Sluice remembers. A file that could not be read is never overwritten.
pub struct Catalog {
    store: Store,
    servers: Vec<ServerProfile>,
    /// Servers another instance has removed, for the tabs that still have them.
    elsewhere: Vec<ServerProfile>,
    settings: Settings,
    synced: Synced,
    tabs: SavedTabs,
    schemes: OwnSchemes,
    /// Changes that are collected and written shortly after they were made.
    unsaved_settings: Vec<Change<Settings>>,
    unsaved_synced: Vec<Recorded>,
    damaged: Vec<&'static str>,
    problem: Option<SharedString>,
}

impl Catalog {
    /// The saved choice of language, read ahead of everything else, so that what goes wrong
    /// while loading is already said in it.
    #[must_use]
    pub fn saved_language(store: &Store) -> LanguageChoice {
        // A file that cannot be read is logged and reported by `load`, which follows.
        let settings = store.load::<Settings>(SETTINGS);
        settings.map_or_default(|saved| saved.language)
    }

    /// Where the main window was, read before there is a window to show anything in.
    #[must_use]
    pub fn saved_window(store: &Store) -> Option<WindowPlace> {
        // As with the language, `load` reports a file that cannot be read.
        store.load::<Settings>(SETTINGS).ok()?.window
    }

    /// Reads the data folder.
    #[must_use]
    pub fn load(store: Store) -> Self {
        let (schemes, broken) = OwnSchemes::read(store.folder());
        let mut this = Self {
            store,
            servers: Vec::new(),
            elsewhere: Vec::new(),
            settings: Settings::default(),
            synced: Synced::default(),
            tabs: SavedTabs::default(),
            schemes,
            unsaved_settings: Vec::new(),
            unsaved_synced: Vec::new(),
            damaged: Vec::new(),
            problem: None,
        };
        this.servers = this.read(SERVERS).unwrap_or_default();
        // Read again before every check; here only to say at once that it cannot be.
        let _ = this.read::<sluice_core::KnownHosts>(KNOWN_HOSTS);
        this.settings = this.read(SETTINGS).unwrap_or_default();
        this.synced = this.read(SYNCED).unwrap_or_default();
        this.tabs = this.read(TABS).unwrap_or_default();
        this.problem = this
            .problem
            .take()
            .or_else(|| schemes::problem(&this.schemes, &broken, &this.settings));
        this
    }

    /// Takes in what another instance has saved since. The tabs stay this one's own.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let before = (
            self.servers.clone(),
            self.settings.clone(),
            self.synced.clone(),
        );
        if let Some(servers) = self.read(SERVERS) {
            self.adopt_servers(servers);
        }
        if let Some(settings) = self.read(SETTINGS) {
            self.adopt_settings(settings);
        }
        if let Some(synced) = self.read(SYNCED) {
            self.adopt_synced(synced);
        }
        if before.1.appearance.scheme != self.settings.appearance.scheme {
            self.reload_schemes(cx);
        }
        let changed = before.0 != self.servers || before.1 != self.settings;
        if changed || before.2 != self.synced {
            cx.notify();
        }
    }

    /// The last thing that went wrong with a data file, for the user.
    #[must_use]
    pub fn problem(&self) -> Option<&SharedString> {
        self.problem.as_ref()
    }

    /// Tells the user about something that went wrong while saving.
    pub fn warn(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    fn read<T: DeserializeOwned + Default>(&mut self, file: &'static str) -> Option<T> {
        match self.store.load(file) {
            Ok(value) => {
                self.damaged.retain(|known| *known != file);
                Some(value)
            }
            Err(error) => {
                tracing::error!(%error, "loading failed");
                if !self.damaged.contains(&file) {
                    self.damaged.push(file);
                    self.problem = Some(self.told(&error));
                }
                None
            }
        }
    }

    /// What the user is told about a data file. Files that cannot be read are named
    /// together, so that the latest does not hide the others.
    fn told(&self, error: &StoreError) -> SharedString {
        match error {
            StoreError::Read { file, .. } | StoreError::Damaged { file, .. } => {
                let mut files = self.damaged.clone();
                if !files.contains(file) {
                    files.push(file);
                }
                strings::unreadable(&files).into()
            }
            StoreError::Busy { file } => strings::busy(file).into(),
            StoreError::Write { file, .. } => strings::unsaved(file).into(),
        }
    }

    /// Makes `change` to the file as it is now and returns what it then holds, or `None`
    /// after telling the user why that did not work.
    fn update<T>(&mut self, file: &'static str, change: impl FnOnce(&mut T)) -> Option<T>
    where
        T: Serialize + DeserializeOwned + Default + Clone + PartialEq,
    {
        match self.store.update(file, change) {
            Ok(value) => {
                self.damaged.retain(|known| *known != file);
                Some(value)
            }
            Err(error) => {
                tracing::error!(%error, "saving failed");
                self.problem = Some(self.told(&error));
                None
            }
        }
    }
}

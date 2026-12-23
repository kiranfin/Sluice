//! The saved servers, trusted keys and settings, and their files.

use std::{collections::HashSet, path::PathBuf, time::Duration};

use gpui_kit::{Context, SharedString};
use serde::Serialize;
use sluice_core::{
    ColorScheme, HostKey, KnownHosts, RemotePath, ServerId, ServerProfile, Settings, Stamp, Store,
    Synced, Trust,
};

use super::SavedTabs;
use crate::{strings, theme::OwnSchemes};

const SERVERS: &str = "servers.json";
const KNOWN_HOSTS: &str = "known_hosts.json";
const SETTINGS: &str = "settings.json";
const SYNCED: &str = "synced.json";
const TABS: &str = "tabs.json";
/// What changes many times in a row is collected this long, so that many small files or a
/// dragged divider do not rewrite a whole file every time.
const WRITE_DELAY: Duration = Duration::from_millis(500);

/// Everything Sluice remembers. A file that could not be read is never overwritten.
pub struct Catalog {
    store: Store,
    servers: Vec<ServerProfile>,
    known_hosts: KnownHosts,
    settings: Settings,
    synced: Synced,
    tabs: SavedTabs,
    schemes: OwnSchemes,
    /// Files whose write is already on its way.
    pending: HashSet<&'static str>,
    damaged: Vec<&'static str>,
    problem: Option<SharedString>,
}

impl Catalog {
    /// Reads the data folder.
    #[must_use]
    pub fn load(store: Store) -> Self {
        let mut damaged = Vec::new();
        let servers = read(&store, SERVERS, &mut damaged);
        let known_hosts = read(&store, KNOWN_HOSTS, &mut damaged);
        let settings = read(&store, SETTINGS, &mut damaged);
        let synced = read(&store, SYNCED, &mut damaged);
        let tabs = read(&store, TABS, &mut damaged);
        let (schemes, broken) = OwnSchemes::read(store.folder());
        let file_problem = damaged.first().map(|file| strings::unreadable(file).into());
        let problem = file_problem.or_else(|| scheme_problem(&schemes, &broken, &settings));
        Self {
            schemes,
            store,
            servers,
            known_hosts,
            settings,
            synced,
            tabs,
            pending: HashSet::new(),
            damaged,
            problem,
        }
    }

    /// The saved servers in the order they were added.
    #[must_use]
    pub fn servers(&self) -> &[ServerProfile] {
        &self.servers
    }

    /// One saved server.
    #[must_use]
    pub fn server(&self, id: &ServerId) -> Option<&ServerProfile> {
        self.servers.iter().find(|server| server.id == *id)
    }

    /// The current settings.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The user's own color schemes.
    #[must_use]
    pub fn schemes(&self) -> &OwnSchemes {
        &self.schemes
    }

    /// Reads the color schemes again, after their files may have changed.
    pub fn reload_schemes(&mut self, cx: &mut Context<Self>) {
        let (schemes, broken) = OwnSchemes::read(self.store.folder());
        self.problem = scheme_problem(&schemes, &broken, &self.settings).or(self.problem.take());
        self.schemes = schemes;
        cx.notify();
    }

    /// Writes a new color scheme that looks like the chosen one, chooses it and returns its
    /// file.
    pub fn new_scheme(&mut self, cx: &mut Context<Self>) -> Option<PathBuf> {
        let chosen = &self.settings.appearance.scheme;
        match self.schemes.create(self.store.folder(), chosen) {
            Ok((name, path)) => {
                self.reload_schemes(cx);
                self.change_settings(
                    |settings| settings.appearance.scheme = ColorScheme::Own(name),
                    cx,
                );
                Some(path)
            }
            Err(error) => {
                tracing::error!(%error, "a color scheme cannot be written");
                self.warn(strings::SCHEME_NOT_CREATED, cx);
                None
            }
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

    /// Adds `server` or replaces the one with the same id.
    pub fn save_server(&mut self, server: ServerProfile, cx: &mut Context<Self>) {
        match self.servers.iter_mut().find(|known| known.id == server.id) {
            Some(known) => *known = server,
            None => self.servers.push(server),
        }
        self.write_servers(cx);
    }

    /// Forgets a server.
    pub fn remove_server(&mut self, id: &ServerId, cx: &mut Context<Self>) {
        self.servers.retain(|server| server.id != *id);
        self.write_servers(cx);
    }

    /// Records a successful login.
    pub fn touch(&mut self, id: &ServerId, now: i64, cx: &mut Context<Self>) {
        if let Some(server) = self.servers.iter_mut().find(|server| server.id == *id) {
            server.last_connected = Some(now);
            self.write_servers(cx);
        }
    }

    /// What to think of the key a server presents, or `None` if the trusted keys could not
    /// be read and therefore nothing can be checked.
    #[must_use]
    pub fn check_key(&self, host: &str, port: u16, key: &HostKey) -> Option<Trust> {
        (!self.damaged.contains(&KNOWN_HOSTS)).then(|| self.known_hosts.check(host, port, key))
    }

    /// Remembers the key of a server.
    pub fn trust(&mut self, host: &str, port: u16, key: HostKey, now: i64, cx: &mut Context<Self>) {
        self.known_hosts.trust(host, port, key, now);
        let written = self.write(KNOWN_HOSTS, &self.known_hosts);
        self.report(written, cx);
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
        if !self.synced.record(server, path, local, remote) {
            return;
        }
        cx.notify();
        self.write_soon(SYNCED, cx);
    }

    /// The tabs that were open last.
    #[must_use]
    pub fn tabs(&self) -> &SavedTabs {
        &self.tabs
    }

    /// Remembers the open tabs. Views are only told when that fails, so that they can call
    /// this whenever something may have changed.
    pub fn save_tabs(&mut self, tabs: SavedTabs, cx: &mut Context<Self>) {
        // Without the server list every tab would look like one of a removed server.
        if tabs == self.tabs || self.damaged.contains(&SERVERS) {
            return;
        }
        self.tabs = tabs;
        if let Err(problem) = self.write(TABS, &self.tabs) {
            self.warn(problem, cx);
        }
    }

    /// Changes and saves the settings.
    pub fn change_settings(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        change(&mut self.settings);
        let written = self.write(SETTINGS, &self.settings);
        self.report(written, cx);
    }

    /// Changes the settings now and saves them shortly after, for what changes with every
    /// move of the pointer.
    pub fn drag_settings(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        change(&mut self.settings);
        cx.notify();
        self.write_soon(SETTINGS, cx);
    }

    /// Writes `settings.json` or `synced.json` a little later, once for many changes.
    fn write_soon(&mut self, file: &'static str, cx: &mut Context<Self>) {
        if !self.pending.insert(file) {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WRITE_DELAY).await;
            // The catalog is gone when the window closes; then the change is lost, which
            // costs a size the user dragged or a mark that says "changed".
            this.update(cx, |this, cx| {
                this.pending.remove(file);
                let written = if file == SYNCED {
                    this.write(SYNCED, &this.synced)
                } else {
                    this.write(SETTINGS, &this.settings)
                };
                this.report(written, cx);
            })
            .ok();
        })
        .detach();
    }

    fn write_servers(&mut self, cx: &mut Context<Self>) {
        let written = self.write(SERVERS, &self.servers);
        self.report(written, cx);
    }

    fn write<T: Serialize>(&self, file: &'static str, value: &T) -> Result<(), SharedString> {
        if self.damaged.contains(&file) {
            return Err(strings::unreadable(file).into());
        }
        self.store.save(file, value).map_err(|error| {
            tracing::error!(%error, "saving failed");
            strings::unsaved(file).into()
        })
    }

    fn report(&mut self, written: Result<(), SharedString>, cx: &mut Context<Self>) {
        if let Err(problem) = written {
            self.problem = Some(problem);
        }
        cx.notify();
    }
}

/// What to say about color schemes that cannot be used.
fn scheme_problem(
    schemes: &OwnSchemes,
    broken: &[String],
    settings: &Settings,
) -> Option<SharedString> {
    if let Some(name) = broken.first() {
        return Some(strings::scheme_unreadable(name).into());
    }
    match &settings.appearance.scheme {
        ColorScheme::Own(name) if !schemes.has(&settings.appearance.scheme) => {
            Some(strings::scheme_missing(name).into())
        }
        _ => None,
    }
}

fn read<T: serde::de::DeserializeOwned + Default>(
    store: &Store,
    file: &'static str,
    damaged: &mut Vec<&'static str>,
) -> T {
    store.load(file).unwrap_or_else(|error| {
        tracing::error!(%error, "loading failed");
        damaged.push(file);
        T::default()
    })
}

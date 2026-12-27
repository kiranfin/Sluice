//! Upload on save: the linked folders of every connected server that wants it are watched,
//! and what is saved there goes up.

mod disk;
mod report;
mod round;
mod status;
mod watched;

use std::{collections::HashMap, sync::Arc, time::Duration};

use gpui_kit::{Context, Entity, Task};
use sluice_core::ServerId;
use sluice_remote::RemoteFs;

use self::{disk::Rules, watched::Watched};
pub use self::{
    report::{Conflict, Off},
    status::{SaveStatus, UploadTarget},
};
use super::{Arrived, Catalog, Transfers, UploadEnded};
use crate::services::{Changes, FolderWatcher, Noticed};

/// Changes are collected until this long nothing more has happened.
const QUIET: Duration = Duration::from_millis(500);

/// The watched folders of all connected servers.
pub struct Saves {
    watcher: Arc<dyn FolderWatcher>,
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    watched: HashMap<ServerId, Watched>,
    /// Every server that is connected, the one in front first.
    connected: Vec<ServerId>,
}

impl Saves {
    /// Watches nothing yet.
    #[must_use]
    pub fn new(
        watcher: Arc<dyn FolderWatcher>,
        catalog: Entity<Catalog>,
        transfers: Entity<Transfers>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&transfers, |this, _, ended: &UploadEnded, cx| {
            this.upload_ended(&ended.0, cx);
        })
        .detach();
        cx.subscribe(&transfers, |this, _, arrived: &Arrived, cx| {
            this.arrived(arrived, cx);
        })
        .detach();
        Self {
            watcher,
            catalog,
            transfers,
            watched: HashMap::new(),
            connected: Vec::new(),
        }
    }

    /// Keeps to the servers that are connected right now, and to what is saved about them.
    pub fn follow(
        &mut self,
        connected: Vec<(ServerId, Arc<dyn RemoteFs>)>,
        cx: &mut Context<Self>,
    ) {
        let ids: Vec<ServerId> = connected.iter().map(|(id, _)| id.clone()).collect();
        let others = ids != self.connected;
        self.connected = ids;
        let catalog = self.catalog.read(cx);
        let mut wanted = HashMap::new();
        for (id, files) in connected {
            let server = catalog.server(&id);
            if let Some(server) = server.filter(|server| server.uploads_on_save()) {
                wanted.entry(id).or_insert((files, Rules::of(server)));
            }
        }
        let before = self.watched.len();
        self.watched.retain(|id, watched| {
            let kept = wanted.get(id);
            kept.is_some_and(|(_, rules)| *rules == watched.rules)
        });
        let mut changed = others || before != self.watched.len();
        for (id, (files, rules)) in wanted {
            if let Some(watched) = self.watched.get_mut(&id) {
                watched.files = files;
            } else {
                let watched = self.watch(&id, Watched::new(files, rules), cx);
                self.watched.insert(id, watched);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }

    fn watch(&self, server: &ServerId, mut watched: Watched, cx: &mut Context<Self>) -> Watched {
        let changes = Changes::default();
        match self
            .watcher
            .watch(&watched.rules.folders(), changes.clone())
        {
            Ok(guard) => {
                watched.guard = Some(guard);
                watched.listening = Some(Self::listen(server.clone(), changes, cx));
                let rules = watched.rules.clone();
                watched.reading = Some(Self::read_folders(server.clone(), rules, cx));
            }
            Err(error) => {
                tracing::warn!(%error, "a folder cannot be watched");
                let broken = watched.rules.unreadable();
                watched.off = Some(broken.map_or(Off::Unwatched, Off::folder));
            }
        }
        watched
    }

    fn listen(server: ServerId, changes: Changes, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let noticed = changes.next().await;
                let taken = this.update(cx, |this, cx| this.noticed(&server, noticed, cx));
                if taken.is_err() {
                    break;
                }
            }
        })
    }

    /// Reads how the files are now, without asking the server.
    fn read_folders(server: ServerId, rules: Rules, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let read = cx.background_executor().spawn(async move {
                match rules.unreadable() {
                    Some(folder) => Err(folder),
                    None => Ok(rules.read_all()),
                }
            });
            let read = read.await;
            let take = |this: &mut Self, cx: &mut Context<Self>| {
                let Some(watched) = this.watched.get_mut(&server) else {
                    return;
                };
                match read {
                    Ok(files) => watched.known = Some(files),
                    Err(folder) => watched.off = Some(Off::folder(folder)),
                }
                cx.notify();
                this.wait_for_quiet(&server, cx);
            };
            // Nobody waits for it once the window is gone.
            this.update(cx, take).ok();
        })
    }

    fn noticed(&mut self, server: &ServerId, noticed: Noticed, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        // What is saved during a pause stays where it is.
        if watched.paused || watched.off.is_some() {
            return;
        }
        watched.pending.add(noticed);
        self.wait_for_quiet(server, cx);
    }

    fn wait_for_quiet(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        if watched.pending.is_empty() {
            return;
        }
        let server = server.clone();
        watched.quiet = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(QUIET).await;
            // Nobody waits for it once the window is gone.
            this.update(cx, |this, cx| this.begin_round(&server, cx))
                .ok();
        }));
    }

    /// Looks at what has been collected, unless a round is still going on.
    fn begin_round(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        let ready = watched.known.is_some() && watched.round.is_none() && watched.off.is_none();
        if !ready || watched.paused || watched.pending.is_empty() {
            return;
        }
        let noticed = std::mem::take(&mut watched.pending);
        let (server, rules) = (server.clone(), watched.rules.clone());
        watched.round = Some(cx.spawn(async move |this, cx| {
            round::run(this, server, rules, noticed, cx).await;
        }));
    }

    fn round_over(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        if let Some(watched) = self.watched.get_mut(server) {
            watched.round = None;
            self.wait_for_quiet(server, cx);
        }
    }

    fn upload_ended(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        for path in std::mem::take(&mut watched.held) {
            watched.pending.paths.entry(path).or_default();
        }
        self.wait_for_quiet(server, cx);
    }
}

//! What the window asks about upload on save and does with it, and what the queue says has
//! arrived.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use gpui_kit::{App, Context, Task};
use sluice_core::{RemotePath, ServerId, closest_linked};
use sluice_remote::{Job, RemoteFs, Writing};

use super::{
    Saves,
    disk::Seen,
    report::{Off, Report},
};
use crate::{model::Arrived, services::Noticed};

/// How long the names of what has arrived stay.
const PRAISE: Duration = Duration::from_secs(6);

/// A server a saved file of this PC can be sent to.
pub struct UploadTarget {
    /// The server.
    pub server: ServerId,
    /// Its name.
    pub name: String,
    /// Whether it is marked as live.
    pub live: bool,
}

/// How upload on save stands for one server.
pub struct SaveStatus<'a> {
    /// The user has stopped it for now.
    pub paused: bool,
    /// Why it has stopped by itself.
    pub off: Option<&'a Off>,
    /// What came of the saves.
    pub report: &'a Report,
}

impl Saves {
    /// A file that was copied either way is as the server has it, whoever asked for it.
    pub(super) fn arrived(&mut self, arrived: &Arrived, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(&arrived.server) else {
            return;
        };
        let transferred = Seen::transferred(arrived.local);
        let (local, seen, ours) = match &arrived.job {
            Job::Upload {
                from, to, writing, ..
            } => {
                if *writing == Writing::Direct {
                    watched.direct.insert(to.as_str().to_owned());
                }
                let queued = watched.queued.remove(to.as_str());
                let exact = queued.filter(|seen| seen.stamp == arrived.local);
                let ours = queued.map(|_| to.name().to_owned());
                (from, exact.unwrap_or(transferred), ours)
            }
            Job::Download { to, .. } => (to, transferred, None),
        };
        if !watched.rules.covers(local) {
            return;
        }
        watched.settled(local.clone(), seen);
        if let Some(name) = ours {
            watched.report.arrived.push(name);
            watched.fade = Some(Self::fade(arrived.server.clone(), cx));
        }
        cx.notify();
    }

    fn fade(server: ServerId, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PRAISE).await;
            let forget = |this: &mut Self, cx: &mut Context<Self>| {
                if let Some(watched) = this.watched.get_mut(&server) {
                    watched.report.arrived.clear();
                    cx.notify();
                }
            };
            // Nothing to forget once the window is gone.
            this.update(cx, forget).ok();
        })
    }

    /// How it stands for `server`, if its saved files are meant to go up.
    #[must_use]
    pub fn status(&self, server: &ServerId) -> Option<SaveStatus<'_>> {
        let watched = self.watched.get(server)?;
        Some(SaveStatus {
            paused: watched.paused,
            off: watched.off.as_ref(),
            report: &watched.report,
        })
    }

    /// How many saved files of `server` wait here for the user.
    #[must_use]
    pub fn held_back(&self, server: &ServerId) -> usize {
        let watched = self.watched.get(server);
        watched.map_or(0, |watched| watched.report.conflicts.len())
    }

    /// Where a saved file of this PC can be sent: the connected server with the closest
    /// linked folder around it. None if upload on save does that anyway.
    #[must_use]
    pub fn upload_target(&self, file: &Path, cx: &App) -> Option<UploadTarget> {
        let catalog = self.catalog.read(cx);
        let connected = self.connected.iter().filter_map(|id| catalog.server(id));
        let server = closest_linked(connected, file)?;
        let goes_by_itself = self.watched.get(&server.id).is_some_and(|watched| {
            !watched.paused && watched.off.is_none() && watched.rules.covers(file)
        });
        (!goes_by_itself).then(|| UploadTarget {
            server: server.id.clone(),
            name: server.name.clone(),
            live: server.production,
        })
    }

    /// The two folders of the pair around a file of this PC.
    #[must_use]
    pub fn pair_around(&self, server: &ServerId, local: &Path) -> Option<(PathBuf, RemotePath)> {
        let links = &self.watched.get(server)?.rules.links;
        let (local, remote) = links.pair_around(local)?;
        Some((local.to_path_buf(), remote.clone()))
    }

    /// The connection for `server`, to look at its files.
    #[must_use]
    pub fn connection(&self, server: &ServerId) -> Option<Arc<dyn RemoteFs>> {
        let watched = self.watched.get(server)?;
        Some(Arc::clone(&watched.files))
    }

    /// Stops it for now, or goes on. What was saved in between stays where it is.
    pub fn toggle_pause(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        watched.paused = !watched.paused;
        watched.pending = Noticed::default();
        watched.held.clear();
        watched.unsent.clear();
        watched.retry = None;
        watched.quiet = None;
        watched.round = None;
        cx.notify();
    }

    /// The user looks at the large change now.
    pub fn take_up_flood(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        if let Some(watched) = self.watched.get_mut(server) {
            watched.report.flood = None;
            cx.notify();
        }
    }
}

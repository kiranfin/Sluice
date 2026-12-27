//! The packing and unpacking that runs on the servers, one job per server at a time. It goes
//! on whatever its tab shows.

use std::time::Duration;

use gpui_kit::{AsyncApp, Context, EventEmitter, SharedString, WeakEntity};
use sluice_core::{RemotePath, ServerId};
use sluice_remote::{ArchiveEvent, ArchiveEvents, ArchiveFailure, ArchiveStop, Archiving};

use crate::strings;

/// How long reports gather before they are drawn, so that many small files leave the window
/// its time.
const PAUSE: Duration = Duration::from_millis(50);

/// What is done with an archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveWork {
    /// An archive becomes a folder.
    Unpack,
    /// Files and folders become an archive.
    Pack,
}

/// What a job is about.
#[derive(Debug, Clone)]
pub struct ArchiveTask {
    /// The server it runs on.
    pub server: ServerId,
    /// Its name, for messages.
    pub server_name: SharedString,
    /// The folder it works in.
    pub folder: RemotePath,
    /// Which way round.
    pub work: ArchiveWork,
    /// The name of the archive.
    pub archive: String,
    /// The entry that is in the folder once it is done.
    pub makes: String,
    /// What is packed, to offer it again; empty for unpacking.
    pub names: Vec<String>,
}

impl ArchiveTask {
    /// What is being done, for the strip and for messages.
    #[must_use]
    pub fn what(&self) -> String {
        match self.work {
            ArchiveWork::Unpack => strings::being_unpacked(&self.archive),
            ArchiveWork::Pack => strings::being_packed(&self.archive),
        }
    }
}

/// A job that runs.
pub struct ArchiveRun {
    /// What it is about.
    pub task: ArchiveTask,
    /// How many entries are done.
    pub done: usize,
    /// Of how many, or zero while that is not known.
    pub total: usize,
    /// Ends it; gone once it has been asked to.
    stop: Option<ArchiveStop>,
}

impl ArchiveRun {
    /// Whether it has been asked to end.
    #[must_use]
    pub fn stopping(&self) -> bool {
        self.stop.is_none()
    }
}

/// A job has ended.
pub struct ArchiveEnded {
    /// What it was about.
    pub task: ArchiveTask,
    /// Never a report of progress.
    pub end: ArchiveEvent,
}

/// All running jobs.
#[derive(Default)]
pub struct Archives {
    runs: Vec<ArchiveRun>,
}

impl EventEmitter<ArchiveEnded> for Archives {}

impl Archives {
    /// The job of a server.
    #[must_use]
    pub fn of(&self, server: &ServerId) -> Option<&ArchiveRun> {
        self.runs.iter().find(|run| run.task.server == *server)
    }

    /// How many jobs run.
    #[must_use]
    pub fn running(&self) -> usize {
        self.runs.len()
    }

    /// The jobs that run.
    pub fn all(&self) -> impl Iterator<Item = &ArchiveRun> {
        self.runs.iter()
    }

    /// Follows a job that has been started. Its server must not have one already: the
    /// caller asks [`Self::of`] before it starts anything.
    pub fn follow(&mut self, task: ArchiveTask, job: Archiving, cx: &mut Context<Self>) {
        let server = task.server.clone();
        let Archiving { stopper, events } = job;
        self.runs.push(ArchiveRun {
            task,
            done: 0,
            total: 0,
            stop: Some(stopper),
        });
        cx.spawn(async move |this, cx| Self::read(&this, &server, events, cx).await)
            .detach();
        cx.notify();
    }

    /// Asks the job of a server to end. It stays until it has removed what it made.
    pub fn stop(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let mut runs = self.runs.iter_mut();
        if let Some(run) = runs.find(|run| run.task.server == *server) {
            if let Some(stop) = run.stop.take() {
                stop.stop();
            }
            cx.notify();
        }
    }

    /// Asks every job to end.
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        for stop in self.runs.iter_mut().filter_map(|run| run.stop.take()) {
            stop.stop();
        }
        cx.notify();
    }

    async fn read(
        this: &WeakEntity<Self>,
        server: &ServerId,
        mut events: ArchiveEvents,
        cx: &mut AsyncApp,
    ) {
        loop {
            let mut event = events.next().await;
            // Only the newest of what has piled up matters; an end is never followed.
            while let Some(newer) = events.waiting() {
                event = Some(newer);
            }
            // The reports end without an end only if the job itself is gone.
            let event = event.unwrap_or(ArchiveEvent::Stopped);
            let going = matches!(event, ArchiveEvent::Progress { .. });
            let taken = this.update(cx, |this, cx| this.take(server, event, cx));
            if taken.is_err() || !going {
                break;
            }
            cx.background_executor().timer(PAUSE).await;
        }
    }

    fn take(&mut self, server: &ServerId, event: ArchiveEvent, cx: &mut Context<Self>) {
        let found = self.runs.iter().position(|run| run.task.server == *server);
        let Some(index) = found else {
            return;
        };
        if let ArchiveEvent::Progress { done, total } = event {
            (self.runs[index].done, self.runs[index].total) = (done, total);
        } else {
            let run = self.runs.remove(index);
            // A job that was stopped says nothing about why it failed to go on.
            let end = match event {
                ArchiveEvent::Failed(ArchiveFailure::Remote(_)) if run.stop.is_none() => {
                    ArchiveEvent::Stopped
                }
                end => end,
            };
            cx.emit(ArchiveEnded {
                task: run.task,
                end,
            });
        }
        cx.notify();
    }
}

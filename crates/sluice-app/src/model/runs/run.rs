//! One run of a command.

use std::time::{Duration, Instant};

use gpui_kit::SharedString;
use sluice_core::{Output, RemotePath, ServerCommand, ServerId};
use sluice_remote::{Finish, Stopper};

use super::{Finished, Request};
use crate::model::now;

/// How far a run has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    /// It runs.
    Running,
    /// It has ended, or nothing more will be heard of it.
    Ended(Finish),
    /// It could not be started; the message says why.
    Refused(SharedString),
}

/// One command that was started, with what it wrote.
pub struct Run {
    /// Names it among all runs.
    pub id: u64,
    /// The server it ran on.
    pub server: ServerId,
    /// The command as it was started.
    pub command: ServerCommand,
    /// Where it ran, `None` for the home folder.
    pub folder: Option<RemotePath>,
    /// When it started, in seconds since 1970.
    pub at: i64,
    /// What it wrote.
    pub output: Output,
    /// How far it has come.
    pub state: RunState,
    /// Whether the user has asked it to end.
    pub stopped: bool,
    started: Instant,
    took: Duration,
    stopper: Option<Stopper>,
}

impl Run {
    pub(super) fn new(id: u64, request: Request, started: Instant) -> Self {
        Self {
            id,
            server: request.server,
            command: request.command,
            folder: request.folder,
            at: now(),
            output: Output::default(),
            state: RunState::Running,
            stopped: false,
            started,
            took: Duration::ZERO,
            stopper: None,
        }
    }

    /// Whether it has not ended yet.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.state == RunState::Running
    }

    /// How long it has run, or ran.
    #[must_use]
    pub fn took(&self, now: Instant) -> Duration {
        if self.is_running() {
            now.saturating_duration_since(self.started)
        } else {
            self.took
        }
    }

    pub(super) fn stop(&mut self) {
        if !self.is_running() || self.stopped {
            return;
        }
        self.stopped = true;
        if let Some(stopper) = &self.stopper {
            stopper.stop();
        }
    }

    /// Takes the way to stop it, which a stop asked for in the meantime uses at once.
    pub(super) fn attach(&mut self, stopper: Stopper) {
        if self.stopped {
            stopper.stop();
        }
        self.stopper = Some(stopper);
    }

    /// Closes the run and returns what is told about it.
    pub(super) fn end(&mut self, state: RunState, now: Instant) -> Finished {
        self.took = now.saturating_duration_since(self.started);
        let good = state == RunState::Ended(Finish::Code(0));
        self.state = state;
        self.stopper = None;
        Finished {
            id: self.id,
            server: self.server.clone(),
            name: self.command.name.clone(),
            good,
            took: self.took,
        }
    }
}

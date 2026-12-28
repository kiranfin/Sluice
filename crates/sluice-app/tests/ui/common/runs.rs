//! The server commands of an invented server: a test sees what was asked for and lets each
//! one write and end.

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use sluice_core::RemotePath;
use sluice_remote::{Execution, ExecutionEvent, ExecutionPeer, Finish, RemoteError};

/// One command that was started.
struct Started {
    line: String,
    folder: Option<String>,
    peer: ExecutionPeer,
}

/// Every command that was started.
#[derive(Default)]
pub struct Runs {
    started: Mutex<Vec<Started>>,
    /// Requests to run something fail, as with a connection without a free session.
    pub refused: AtomicBool,
}

impl Runs {
    /// What the server answers to a command.
    pub fn execute(
        &self,
        line: String,
        folder: Option<RemotePath>,
    ) -> Result<Execution, RemoteError> {
        if self.refused.load(Ordering::Relaxed) {
            return Err(RemoteError::NoChannel);
        }
        let (execution, peer) = Execution::pair();
        let folder = folder.map(|folder| folder.as_str().to_owned());
        self.started
            .lock()
            .unwrap()
            .push(Started { line, folder, peer });
        Ok(execution)
    }

    /// How many commands have been started.
    pub fn count(&self) -> usize {
        self.started.lock().unwrap().len()
    }

    /// The line and the folder of a command.
    pub fn asked(&self, run: usize) -> (String, Option<String>) {
        let started = self.started.lock().unwrap();
        (started[run].line.clone(), started[run].folder.clone())
    }

    fn report(&self, run: usize, event: ExecutionEvent) {
        let started = self.started.lock().unwrap();
        started[run].peer.events.try_send(event).unwrap();
    }

    /// Lets a command write.
    pub fn write(&self, run: usize, text: &str) {
        let bytes = text.into();
        self.report(
            run,
            ExecutionEvent::Output {
                bytes,
                error: false,
            },
        );
    }

    /// Lets a command write error output.
    pub fn warn(&self, run: usize, text: &str) {
        let bytes = text.into();
        self.report(run, ExecutionEvent::Output { bytes, error: true });
    }

    /// Ends a command.
    pub fn end(&self, run: usize, finish: Finish) {
        self.report(run, ExecutionEvent::Ended(finish));
    }

    /// How often a command has been asked to end since the last call.
    pub fn stops(&self, run: usize) -> usize {
        let mut started = self.started.lock().unwrap();
        let stops = &mut started[run].peer.stops;
        std::iter::from_fn(|| stops.try_recv().ok()).count()
    }
}

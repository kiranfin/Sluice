//! The followed files of an invented server: a test sees what is followed, lets each one
//! write and end, and sees whether it was let go.

use std::sync::Mutex;

use sluice_core::RemotePath;
use sluice_remote::{Execution, ExecutionEvent, ExecutionPeer, Finish};
use tokio::sync::mpsc::error::TryRecvError;

/// One file that is followed.
struct Followed {
    path: String,
    peer: ExecutionPeer,
}

/// Every file that has been followed.
#[derive(Default)]
pub struct Follows(Mutex<Vec<Followed>>);

impl Follows {
    /// What the server answers when a file is to be followed.
    pub fn follow(&self, path: &RemotePath) -> Execution {
        let (execution, peer) = Execution::pair();
        let path = path.as_str().to_owned();
        self.0.lock().unwrap().push(Followed { path, peer });
        execution
    }

    /// How often a file has been followed.
    pub fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    pub fn path(&self, follow: usize) -> String {
        self.0.lock().unwrap()[follow].path.clone()
    }

    fn report(&self, follow: usize, event: ExecutionEvent) {
        self.0.lock().unwrap()[follow]
            .peer
            .events
            .try_send(event)
            .unwrap();
    }

    fn output(&self, follow: usize, text: &str, error: bool) {
        let bytes = text.into();
        self.report(follow, ExecutionEvent::Output { bytes, error });
    }

    /// Lets the file grow.
    pub fn write(&self, follow: usize, text: &str) {
        self.output(follow, text, false);
    }

    /// Lets `tail`, or the script around it, say something.
    pub fn say(&self, follow: usize, text: &str) {
        self.output(follow, text, true);
    }

    /// Ends following.
    pub fn end(&self, follow: usize, finish: Finish) {
        self.report(follow, ExecutionEvent::Ended(finish));
    }

    /// Whether its input has been closed, which ends `tail` on a server.
    pub fn let_go(&self, follow: usize) -> bool {
        let input = &mut self.0.lock().unwrap()[follow].peer.input;
        matches!(input.try_recv(), Err(TryRecvError::Disconnected))
    }
}

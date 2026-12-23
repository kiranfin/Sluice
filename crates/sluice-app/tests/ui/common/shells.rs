//! The shells of an invented server: a test sees what the app sends and writes back.

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use sluice_core::TerminalSize;
use sluice_remote::{RemoteError, Shell, ShellPeer, ShellRequest};

/// Every shell that was started, with the size it has now.
#[derive(Default)]
pub struct Shells {
    started: Mutex<Vec<(TerminalSize, ShellPeer)>>,
    /// Requests for a shell are refused.
    pub refused: AtomicBool,
}

impl Shells {
    /// What the server answers to a request for a shell.
    pub fn open(&self, size: TerminalSize) -> Result<Shell, RemoteError> {
        if self.refused.load(Ordering::Relaxed) {
            return Err(RemoteError::NoShell);
        }
        let (shell, peer) = Shell::pair();
        self.started.lock().unwrap().push((size, peer));
        Ok(shell)
    }

    /// How many shells have been started.
    pub fn count(&self) -> usize {
        self.started.lock().unwrap().len()
    }

    /// The size a shell was last given.
    pub fn size(&self, shell: usize) -> TerminalSize {
        self.started.lock().unwrap()[shell].0
    }

    /// Lets a shell write.
    pub fn show(&self, shell: usize, output: &str) {
        let started = self.started.lock().unwrap();
        started[shell].1.output.try_send(output.into()).unwrap();
    }

    /// What has been typed into a shell since the last call. Sizes are noted on the way.
    pub fn typed(&self, shell: usize) -> String {
        let mut started = self.started.lock().unwrap();
        let (size, peer) = &mut started[shell];
        let mut typed = Vec::new();
        while let Ok(request) = peer.requests.try_recv() {
            match request {
                ShellRequest::Data(data) => typed.extend(data),
                ShellRequest::Resize(new) => *size = new,
            }
        }
        String::from_utf8(typed).unwrap()
    }

    /// Whether the app has let go of a shell, which closes it.
    pub fn is_closed(&self, shell: usize) -> bool {
        self.started.lock().unwrap()[shell].1.output.is_closed()
    }

    /// Ends a shell as `exit` would.
    pub fn end(&self, shell: usize) {
        let (_, gone) = Shell::pair();
        self.started.lock().unwrap()[shell].1 = gone;
    }
}

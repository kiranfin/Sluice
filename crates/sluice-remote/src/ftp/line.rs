//! One control connection: who may speak on it, and whether it can still be used.

use std::{
    io,
    ops::{Deref, DerefMut},
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use suppaftp::{FtpError, FtpResult, tokio::AsyncRustlsFtpStream, types::Response};
use tokio::sync::{Mutex, MutexGuard};

use crate::RemoteError;

/// The client of both protocols; plain FTP simply never switches to TLS.
pub(super) type Ftp = AsyncRustlsFtpStream;

/// How long one command may wait for its answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(120);
/// Keeps idle connections from being closed by the server.
const KEEPALIVE: Duration = Duration::from_secs(30);

/// Runs one command with a limit on the wait.
pub(super) async fn answer<T>(command: impl Future<Output = FtpResult<T>>) -> FtpResult<T> {
    let answered = tokio::time::timeout(ANSWER_TIMEOUT, command).await;
    answered.unwrap_or_else(|_| {
        Err(FtpError::ConnectionError(io::Error::from(
            io::ErrorKind::TimedOut,
        )))
    })
}

/// A control connection shared by its wire, its data connections and the keepalive.
pub(super) struct Line {
    ftp: Mutex<Ftp>,
    broken: AtomicBool,
    /// A file is moving: the next reply of the server belongs to it.
    busy: AtomicBool,
}

impl Line {
    /// Takes over a logged in connection and keeps it open while it is idle.
    pub(super) fn start(ftp: Ftp) -> Arc<Self> {
        let line = Arc::new(Self {
            ftp: Mutex::new(ftp),
            broken: AtomicBool::new(false),
            busy: AtomicBool::new(false),
        });
        tokio::spawn(keep_alive(Arc::downgrade(&line)));
        line
    }

    pub(super) fn is_alive(&self) -> bool {
        !self.broken.load(Ordering::Acquire)
    }

    /// Nothing more can be said on it: replies would no longer fit their commands.
    pub(super) fn give_up(&self) {
        self.broken.store(true, Ordering::Release);
    }

    pub(super) fn set_busy(&self, busy: bool) {
        self.busy.store(busy, Ordering::Release);
    }

    /// Waits until the connection is free.
    pub(super) async fn turn(&self) -> Result<Turn<'_>, RemoteError> {
        let ftp = self.ftp.lock().await;
        if !self.is_alive() {
            return Err(RemoteError::Disconnected);
        }
        Ok(Turn::new(ftp, self))
    }
}

/// The right to speak. It ends with [`Turn::done`]; dropped before, a reply may still be on
/// its way, so the connection is given up.
pub(super) struct Turn<'a> {
    ftp: MutexGuard<'a, Ftp>,
    line: &'a Line,
    done: bool,
}

impl<'a> Turn<'a> {
    fn new(ftp: MutexGuard<'a, Ftp>, line: &'a Line) -> Self {
        Self {
            ftp,
            line,
            done: false,
        }
    }

    /// Ends the turn with what the last command answered.
    pub(super) fn done<T>(mut self, result: FtpResult<T>) -> Result<T, RemoteError> {
        self.done = true;
        result.map_err(|error| {
            if breaks(&error) {
                self.line.give_up();
            }
            explain(error)
        })
    }
}

impl Deref for Turn<'_> {
    type Target = Ftp;

    fn deref(&self) -> &Ftp {
        &self.ftp
    }
}

impl DerefMut for Turn<'_> {
    fn deref_mut(&mut self) -> &mut Ftp {
        &mut self.ftp
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        if !self.done {
            self.line.give_up();
        }
    }
}

async fn keep_alive(line: Weak<Line>) {
    loop {
        tokio::time::sleep(KEEPALIVE).await;
        let Some(line) = line.upgrade().filter(|line| line.is_alive()) else {
            return;
        };
        if line.busy.load(Ordering::Acquire) {
            continue;
        }
        let Ok(ftp) = line.ftp.try_lock() else {
            continue;
        };
        let mut turn = Turn::new(ftp, &line);
        let answered = answer(turn.noop()).await;
        if let Err(error) = turn.done(answered) {
            tracing::warn!(%error, "the idle connection is gone");
        }
    }
}

/// Whether the connection is unusable after this.
pub(super) fn breaks(error: &FtpError) -> bool {
    match error {
        FtpError::UnexpectedResponse(reply) => reply.status.code() == 421,
        FtpError::InvalidAddress(_) => false,
        _ => true,
    }
}

/// An error in the terms the app knows.
pub(super) fn explain(error: FtpError) -> RemoteError {
    match error {
        FtpError::ConnectionError(_) => RemoteError::Disconnected,
        FtpError::UnexpectedResponse(reply) => refused(&reply),
        other => RemoteError::Protocol(other.to_string()),
    }
}

fn refused(reply: &Response) -> RemoteError {
    let text = String::from_utf8_lossy(&reply.body).trim().to_owned();
    let lower = text.to_lowercase();
    match reply.status.code() {
        421 => RemoteError::Disconnected,
        530 => RemoteError::AuthRejected,
        553 => RemoteError::PermissionDenied,
        // One code for both; only the words tell.
        550 if lower.contains("denied") || lower.contains("permission") => {
            RemoteError::PermissionDenied
        }
        550 => RemoteError::NotFound,
        _ => RemoteError::Protocol(text),
    }
}

#[cfg(test)]
mod tests {
    use suppaftp::Status;

    use super::*;

    fn reply(code: u32, text: &str) -> RemoteError {
        explain(FtpError::UnexpectedResponse(Response::new(
            Status::from(code),
            text.as_bytes().to_vec(),
        )))
    }

    #[test]
    fn replies_become_what_the_app_can_react_to() {
        assert!(matches!(
            reply(530, "530 Login incorrect."),
            RemoteError::AuthRejected
        ));
        assert!(matches!(
            reply(550, "550 Failed to open file."),
            RemoteError::NotFound
        ));
        let denied = reply(550, "550 a: Permission denied");
        assert!(matches!(denied, RemoteError::PermissionDenied));
        let create = reply(553, "553 Could not create file.");
        assert!(matches!(create, RemoteError::PermissionDenied));
        assert!(matches!(reply(421, "421 Bye."), RemoteError::Disconnected));
    }
}

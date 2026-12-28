//! A script of Sluice that runs behind `sudo`: what it says, line by line or byte by byte,
//! what is sent to it and how it ends.

use std::{collections::VecDeque, time::Duration};

use tokio::time::timeout;

use crate::ssh::exec::{Marker, Passed};
use crate::{Execution, ExecutionEvent, Finish, RemoteError};

/// How long a killed sudo may take to be gone.
const KILL_WAIT: Duration = Duration::from_secs(2);
/// How much of what was said is kept, for the words that matter and for the log.
pub(super) const HEARD: usize = 4096;

/// A script of Sluice that runs behind sudo.
pub(super) struct Rooted {
    pub(super) execution: Execution,
    /// Keeps back the marker of the script on its output.
    pub(super) out: Marker,
    /// What came while the script was waited for.
    pub(super) held: VecDeque<ExecutionEvent>,
    /// Output that no line or piece has taken yet.
    pub(super) output: Vec<u8>,
    /// The start of the error output, to say why something failed.
    pub(super) errors: String,
    pub(super) finish: Option<Finish>,
}

impl Rooted {
    pub(super) fn hold(&mut self, passed: Passed, error: bool) {
        if let Passed::Output(bytes) = passed {
            self.held.push_back(ExecutionEvent::Output { bytes, error });
        }
    }

    /// The next report of the script. After the end it stays the end.
    pub(super) async fn event(&mut self) -> ExecutionEvent {
        loop {
            if let Some(event) = self.held.pop_front() {
                return event;
            }
            match self.execution.events.next().await {
                Some(ExecutionEvent::Output {
                    bytes,
                    error: false,
                }) => {
                    let passed = self.out.pass(&bytes);
                    self.hold(passed, false);
                }
                Some(event) => return event,
                None => return ExecutionEvent::Ended(Finish::Lost),
            }
        }
    }

    /// Takes in one report. `false` once the script has ended.
    async fn advance(&mut self) -> bool {
        if self.finish.is_some() {
            return false;
        }
        match self.event().await {
            ExecutionEvent::Output {
                bytes,
                error: false,
            } => self.output.extend(bytes),
            ExecutionEvent::Output { bytes, .. } => {
                if self.errors.len() < HEARD {
                    self.errors.push_str(&String::from_utf8_lossy(&bytes));
                }
            }
            ExecutionEvent::Ended(finish) => self.finish = Some(finish),
        }
        true
    }

    /// The next line of output, or `None` if the script ended first.
    pub(super) async fn line(&mut self) -> Option<String> {
        loop {
            if let Some(end) = self.output.iter().position(|&byte| byte == b'\n') {
                let line: Vec<u8> = self.output.drain(..=end).collect();
                return Some(String::from_utf8_lossy(&line[..end]).into_owned());
            }
            if !self.advance().await {
                return None;
            }
        }
    }

    /// The next piece of output, of `most` bytes at most, or `None` after the last.
    pub(super) async fn piece(&mut self, most: u64) -> Option<Vec<u8>> {
        while self.output.is_empty() {
            if !self.advance().await {
                return None;
            }
        }
        let most = usize::try_from(most).unwrap_or(usize::MAX);
        let rest = self.output.split_off(most.min(self.output.len()));
        Some(std::mem::replace(&mut self.output, rest))
    }

    /// Why the script did not do its work, once it says nothing more. `said` are the exit
    /// codes that stand for something.
    pub(super) async fn failure(&mut self, said: fn(u32, &str) -> RemoteError) -> RemoteError {
        while self.advance().await {}
        match self.finish {
            Some(Finish::Lost) => RemoteError::Disconnected,
            Some(Finish::Code(code)) => said(code, self.errors.trim()),
            _ => RemoteError::Protocol(self.errors.trim().to_owned()),
        }
    }

    pub(super) async fn send(&self, bytes: Vec<u8>) -> Result<(), RemoteError> {
        if self.execution.input.send(bytes).await {
            Ok(())
        } else {
            Err(RemoteError::Disconnected)
        }
    }

    /// Nothing more follows.
    pub(super) fn close(&mut self) {
        self.execution.input.close();
    }

    /// Ends a sudo that still waits, so that it counts no failed login.
    pub(super) async fn kill(&mut self) {
        self.execution.stopper.kill();
        if timeout(KILL_WAIT, self.gone()).await.is_err() {
            // A server that passes no signal on: then the closed input has to do.
            self.close();
            let _ = timeout(KILL_WAIT, self.gone()).await;
        }
    }

    async fn gone(&mut self) {
        while !matches!(
            self.execution.events.next().await,
            None | Some(ExecutionEvent::Ended(_))
        ) {}
    }

    /// The script as a command like any other, which ends once its input is closed.
    pub(super) fn into_execution(mut self) -> Execution {
        let (execution, mut peer) = Execution::pair();
        tokio::spawn(async move {
            let mut open = true;
            loop {
                tokio::select! {
                    event = self.event() => {
                        let ended = matches!(event, ExecutionEvent::Ended(_));
                        if peer.events.send(event).await.is_err() || ended {
                            break;
                        }
                    }
                    bytes = peer.input.recv(), if open => {
                        if let Some(bytes) = bytes {
                            // Fails only once the script has ended, which its events say.
                            drop(self.send(bytes).await);
                        } else {
                            open = false;
                            self.close();
                        }
                    }
                    // A signal does not reach what runs as root, the closed input does.
                    Some(_) = peer.stops.recv(), if open => {
                        open = false;
                        self.close();
                    }
                }
            }
        });
        execution
    }
}

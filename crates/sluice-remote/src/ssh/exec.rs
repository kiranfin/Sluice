//! Programs on the server without a terminal: a command in the login shell, whose input is
//! closed, and the scripts of Sluice.

pub(crate) mod archive;
mod find;
mod marker;
mod script;

use std::{sync::Arc, time::Duration};

use russh::client::Msg;
use russh::{Channel, ChannelMsg, Sig};
use sluice_core::{RemotePath, shell_quote, unique_id};
use tokio::io::{AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};

use super::{Connection, protocol};
use crate::{Execution, ExecutionEvent, ExecutionPeer, Finish, RemoteError, Stop};
pub(super) use marker::{Marker, Passed};
pub(super) use script::FOLLOW;

/// Goes to the folder and becomes the login shell, which runs the line. Its words: the
/// marker, the folder or nothing, the announcement and the line. `sh` runs it, because the
/// login shell may write `if` and `case` its own way. It must hold no quote, backslash or
/// exclamation mark, which some login shells would read before `sh` does.
const SCRIPT: &str = r#"if [ -n "$2" ]; then cd -- "$2" || { echo "$1-nofolder"; exit 1; }; fi; nl=$(echo; echo x); nl=${nl%x}; s="${SHELL:-/bin/sh}"; case "${s##*/}" in csh|tcsh) exec "$s" -c "$3$nl$4";; esac; exec "$s" -l -c "$3$nl$4""#;
/// How long a command may take to end after it was asked to.
const STOP_WAIT: Duration = Duration::from_secs(5);
/// How long a program left in the background may hold the channel after the command ended.
const LINGER: Duration = Duration::from_secs(2);
/// The longest signal name a server may make up.
const SIGNAL_LETTERS: usize = 16;

impl Connection {
    /// Runs `line` in the login shell, so that programs are found as in the terminal, and in
    /// `folder` if one is given. If the folder cannot be entered, the line does not run. The
    /// command keeps the connection open as long as it runs. Has to run inside a runtime.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or the line cannot be written safely.
    pub async fn execute(
        self: Arc<Self>,
        line: &str,
        folder: Option<&RemotePath>,
    ) -> Result<Execution, RemoteError> {
        let marker = new_marker();
        let command = command(&marker, folder, line).ok_or_else(unwritable)?;
        let mut execution = self.start(command, State::new(&marker)).await?;
        execution.input.close();
        Ok(execution)
    }

    /// Runs `command` in a channel of its own, followed by what `state` waits for.
    async fn start(
        self: Arc<Self>,
        command: String,
        state: State,
    ) -> Result<Execution, RemoteError> {
        let channel = self.channel().await?;
        channel.exec(true, command).await.map_err(protocol)?;
        let (execution, peer) = Execution::pair();
        tokio::spawn(run(self, channel, peer, state));
        Ok(execution)
    }
}

/// A word that no output holds by chance.
pub(super) fn new_marker() -> String {
    format!("sluice-{}", unique_id())
}

fn unwritable() -> RemoteError {
    protocol("the command has a control character")
}

/// What is sent to the server, or `None` if something cannot be written safely.
fn command(marker: &str, folder: Option<&RemotePath>, line: &str) -> Option<String> {
    let folder = shell_quote(folder.map_or("", RemotePath::as_str))?;
    // The first line of the command writes the marker to both outputs, whatever shell
    // reads it. What the login shell said before that is not the command's.
    let announce = shell_quote(&format!("sh -c 'echo {marker}; echo {marker} >&2'"))?;
    let line = shell_quote(line)?;
    Some(format!(
        "exec sh -c '{SCRIPT}' sh {marker} {folder} {announce} {line}"
    ))
}

/// Carries the output until the channel closes, and stops the command when asked to.
async fn run(
    connection: Arc<Connection>,
    channel: Channel<Msg>,
    peer: ExecutionPeer,
    mut state: State,
) {
    let (mut read, write) = channel.split();
    let ExecutionPeer {
        mut stops,
        input,
        events,
    } = peer;
    // Beside the reading, so that a program that writes before it reads blocks neither.
    tokio::spawn(feed(write.make_writer(), input));
    let mut stoppable = true;
    loop {
        tokio::select! {
            message = read.wait() => {
                let Some(message) = message else { break };
                if matches!(message, ChannelMsg::Close) {
                    break;
                }
                if let Some((bytes, error)) = state.take(message) {
                    let output = ExecutionEvent::Output { bytes, error };
                    // Nobody listens only when the program closes.
                    if events.send(output).await.is_err() {
                        break;
                    }
                }
            }
            asked = stops.recv(), if stoppable => {
                stoppable = false;
                if let Some(asked) = asked {
                    state.stop();
                    let signal = match asked {
                        Stop::Ask => Sig::TERM,
                        Stop::Kill => Sig::KILL,
                    };
                    if let Err(error) = write.signal(signal).await {
                        tracing::warn!(%error, "the signal to end was not sent");
                    }
                }
            }
            () = until(state.deadline) => break,
        }
    }
    let ended = ExecutionEvent::Ended(state.finish(connection.is_closed()));
    // A failing goodbye changes nothing, and nobody may listen any more.
    let _ = write.close().await;
    let _ = events.send(ended).await;
}

/// Carries what is sent to the program, and closes its input once nothing more follows.
async fn feed(writer: impl AsyncWrite + Send, mut input: mpsc::Receiver<Vec<u8>>) {
    let mut writer = std::pin::pin!(writer);
    while let Some(bytes) = input.recv().await {
        if let Err(error) = writer.write_all(&bytes).await {
            tracing::debug!(%error, "the program takes no more input");
            return;
        }
    }
    // Fails only once the channel is gone, which ends the program as well.
    let _ = writer.shutdown().await;
}

async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// What is known about a command so far.
struct State {
    normal: Marker,
    error: Marker,
    finish: Option<Finish>,
    no_folder: bool,
    stopping: bool,
    /// When the channel is closed even though the server has not.
    deadline: Option<Instant>,
}

impl State {
    fn new(marker: &str) -> Self {
        Self {
            normal: Marker::new(marker),
            error: Marker::new(marker),
            finish: None,
            no_folder: false,
            stopping: false,
            deadline: None,
        }
    }

    /// Gives up if the marker has not come within `patience`. A login that only transfers
    /// files never writes it, and does not end while its input is open.
    fn within(mut self, patience: Duration) -> Self {
        self.deadline = Some(Instant::now() + patience);
        self
    }

    /// Takes in what the server says and returns what of it is output of the command.
    fn take(&mut self, message: ChannelMsg) -> Option<(Vec<u8>, bool)> {
        match message {
            ChannelMsg::Data { data } => self.written(&data, false),
            ChannelMsg::ExtendedData { data, ext: 1 } => self.written(&data, true),
            ChannelMsg::ExitStatus { exit_status } => {
                self.ended(Finish::Code(exit_status));
                None
            }
            ChannelMsg::ExitSignal { signal_name, .. } => {
                self.ended(Finish::Signal(signal(&signal_name)));
                None
            }
            // The server refuses to run anything.
            ChannelMsg::Failure => {
                self.deadline = Some(Instant::now());
                None
            }
            _ => None,
        }
    }

    fn written(&mut self, data: &[u8], error: bool) -> Option<(Vec<u8>, bool)> {
        let marker = if error {
            &mut self.error
        } else {
            &mut self.normal
        };
        let passed = marker.pass(data);
        // The program runs: from here on it may take as long as it likes.
        if self.normal.has_passed() && self.finish.is_none() && !self.stopping {
            self.deadline = None;
        }
        match passed {
            Passed::Nothing => None,
            Passed::Output(bytes) => Some((bytes, error)),
            Passed::NoFolder => {
                self.no_folder = true;
                None
            }
        }
    }

    /// The command ended; only what a background program writes may still come.
    fn ended(&mut self, finish: Finish) {
        self.finish = Some(finish);
        self.deadline = Some(Instant::now() + LINGER);
    }

    fn stop(&mut self) {
        self.stopping = true;
        if self.finish.is_none() {
            self.deadline = Some(Instant::now() + STOP_WAIT);
        }
    }

    fn finish(self, lost: bool) -> Finish {
        if self.no_folder {
            return Finish::NoFolder;
        }
        // A login that only transfers files answers without ever writing the marker.
        let silent = !self.normal.has_passed() && !lost && !self.stopping;
        match self.finish {
            _ if silent => Finish::NoCommands,
            Some(finish) => finish,
            None if lost => Finish::Lost,
            None => Finish::Unknown,
        }
    }
}

/// The name of a signal. An unknown one is the server's word, so only its letters count.
fn signal(signal: &Sig) -> String {
    match signal {
        Sig::Custom(name) => name
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(SIGNAL_LETTERS)
            .collect(),
        known => format!("{known:?}"),
    }
}

#[cfg(test)]
mod tests;

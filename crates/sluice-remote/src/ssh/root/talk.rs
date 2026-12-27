//! The conversation with `sudo` until the script behind it runs, and that script afterwards.

#[cfg(test)]
mod tests;

use std::{collections::VecDeque, sync::Arc, time::Duration};

use secrecy::{ExposeSecret as _, SecretString};
use sluice_core::unique_id;
use tokio::time::timeout;

use super::{
    RootWord,
    rooted::{HEARD, Rooted},
};
use crate::ssh::{
    Connection,
    exec::{Marker, new_marker},
};
use crate::{Execution, ExecutionEvent, Finish, NoRoot, RemoteError};

/// Becomes `sudo`, so that a signal reaches it. Its words: the marker, the prompt, then the
/// script and the words of the script. It holds no quote, backslash or exclamation mark.
const LAUNCH: &str = r#"echo "$1"; echo "$1" >&2; LC_ALL=C; export LC_ALL; p=$2; shift 2; exec sudo -S -p "$p" -- sh -c "$@""#;

/// How long sudo may take until the script behind it runs.
const PATIENCE: Duration = Duration::from_secs(30);

/// What sudo says that means it will not do it.
const REFUSALS: [(&str, NoRoot); 8] = [
    ("is not in the sudoers file", NoRoot::NotAllowed),
    ("is not allowed to execute", NoRoot::NotAllowed),
    ("may not run sudo", NoRoot::NotAllowed),
    ("I'm afraid I can't do that", NoRoot::NotAllowed),
    ("must have a tty", NoRoot::NeedsTerminal),
    ("a terminal is required", NoRoot::NeedsTerminal),
    ("sudo: not found", NoRoot::Missing),
    ("sudo: command not found", NoRoot::Missing),
];

/// What to do about what sudo has written.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Wait,
    /// It asks for the password.
    Answer,
    /// It asks again, so the password was wrong.
    Rejected,
    Refused(NoRoot),
}

/// What sudo has written since it was last answered.
struct Listener {
    /// The words that ask. `sudo-rs` puts its own around them.
    prompt: String,
    said: String,
    answered: bool,
}

impl Listener {
    fn new(prompt: String) -> Self {
        Self {
            prompt,
            said: String::new(),
            answered: false,
        }
    }

    fn hear(&mut self, bytes: &[u8]) -> Step {
        self.said.push_str(&String::from_utf8_lossy(bytes));
        let refusal = REFUSALS.iter().find(|(words, _)| self.said.contains(words));
        if let Some((_, reason)) = refusal {
            return Step::Refused(*reason);
        }
        if let Some(at) = self.said.find(&self.prompt) {
            self.said.drain(..at + self.prompt.len());
            return if std::mem::replace(&mut self.answered, true) {
                Step::Rejected
            } else {
                Step::Answer
            };
        }
        let mut cut = self.said.len().saturating_sub(HEARD);
        while !self.said.is_char_boundary(cut) {
            cut += 1;
        }
        self.said.drain(..cut);
        Step::Wait
    }
}

/// Runs `script` as root with `words`. The first word it gets is its marker.
pub(super) async fn enter(
    connection: Arc<Connection>,
    script: &'static str,
    words: Vec<String>,
    word: Arc<RootWord>,
) -> Result<Rooted, RemoteError> {
    // On its own, so that a caller who gives up never closes the input of a sudo that waits
    // for the password, which would count as a failed login.
    let talk = tokio::spawn(async move {
        let _turn = word.turn.lock().await;
        let prompt = format!("sluice-pw-{}", unique_id());
        let marker = new_marker();
        let mut all = vec![prompt.as_str(), script, "sh", &marker];
        all.extend(words.iter().map(String::as_str));
        let execution = connection.script(LAUNCH, &all).await?;
        converse(execution, Listener::new(prompt), &marker, &word).await
    });
    talk.await
        .unwrap_or_else(|error| Err(RemoteError::Protocol(error.to_string())))
}

/// Answers sudo until the script says that it is ready, and ends it if that will not come.
async fn converse(
    execution: Execution,
    mut listener: Listener,
    marker: &str,
    word: &RootWord,
) -> Result<Rooted, RemoteError> {
    let mut script = Rooted {
        execution,
        out: Marker::new(marker),
        held: VecDeque::new(),
        output: Vec::new(),
        errors: String::new(),
        finish: None,
    };
    let ready = script.listen(&mut listener, Marker::new(marker), word);
    let outcome = timeout(PATIENCE, ready).await;
    let error = match outcome {
        Ok(Ok(())) => return Ok(script),
        Ok(Err(error)) => error,
        Err(_) => RemoteError::NoRoot(NoRoot::Unanswered),
    };
    if matches!(error, RemoteError::NoRoot(NoRoot::Unanswered)) {
        tracing::warn!(said = listener.said, "sudo did not run the script");
    }
    script.kill().await;
    Err(error)
}

impl Rooted {
    async fn listen(
        &mut self,
        listener: &mut Listener,
        mut ready: Marker,
        word: &RootWord,
    ) -> Result<(), RemoteError> {
        loop {
            match self.execution.events.next().await {
                Some(ExecutionEvent::Output {
                    bytes,
                    error: false,
                }) => {
                    let passed = self.out.pass(&bytes);
                    self.hold(passed, false);
                }
                Some(ExecutionEvent::Output { bytes, .. }) => {
                    let passed = ready.pass(&bytes);
                    if ready.has_passed() {
                        self.hold(passed, true);
                        return Ok(());
                    }
                    self.answer(listener.hear(&bytes), word).await?;
                }
                Some(ExecutionEvent::Ended(Finish::NoCommands)) => {
                    return Err(RemoteError::NoShell);
                }
                Some(ExecutionEvent::Ended(Finish::Lost)) | None => {
                    return Err(RemoteError::Disconnected);
                }
                Some(ExecutionEvent::Ended(_)) => {
                    return Err(RemoteError::NoRoot(NoRoot::Unanswered));
                }
            }
        }
    }

    async fn answer(&mut self, step: Step, word: &RootWord) -> Result<(), RemoteError> {
        match step {
            Step::Wait => Ok(()),
            Step::Answer => {
                let password = word.get();
                let password =
                    password.ok_or(RemoteError::NeedsRootPassword { rejected: false })?;
                self.send(line(&password)).await
            }
            Step::Rejected => {
                word.keep(None);
                Err(RemoteError::NeedsRootPassword { rejected: true })
            }
            Step::Refused(reason) => Err(RemoteError::NoRoot(reason)),
        }
    }
}

/// The password as the line sudo reads.
fn line(password: &SecretString) -> Vec<u8> {
    let mut line = password.expose_secret().as_bytes().to_vec();
    line.push(b'\n');
    line
}

//! Reading and writing with `sudo`, without a terminal. Its password goes to it only after it
//! has asked, and content only after the script behind it has said that it is ready, so that
//! a `sudo` that wants no password never gets one.

mod read;
mod rooted;
mod talk;
mod write;

use std::sync::{Arc, Mutex, PoisonError};

use secrecy::{ExposeSecret as _, SecretString};
use sluice_core::{RemotePath, Stamp};

use super::{Connection, exec::FOLLOW};
use crate::{Control, Execution, Job, Phase, Receipt, RemoteError};

/// The password for sudo, kept in memory as long as the connection.
#[derive(Default)]
pub(crate) struct RootWord {
    word: Mutex<Option<SecretString>>,
    /// Held while sudo is talked to, so that a wrong password is sent once and not by
    /// everything that waits for root at the same time.
    turn: tokio::sync::Mutex<()>,
}

impl RootWord {
    /// Keeps `password`, or forgets the one that is kept. `false` for one that sudo would
    /// not take as it is: it reads a line.
    pub(crate) fn keep(&self, password: Option<SecretString>) -> bool {
        let broken = |word: &SecretString| word.expose_secret().contains(['\n', '\r']);
        if password.as_ref().is_some_and(broken) {
            return false;
        }
        *self.word.lock().unwrap_or_else(PoisonError::into_inner) = password;
        true
    }

    /// Hands on what a request came to, and forgets the password if the connection broke
    /// under it: whoever goes on with a new one is asked again.
    pub(crate) fn forget_if_broken<T>(
        &self,
        done: Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        if done.as_ref().err().is_some_and(RemoteError::is_offline) {
            self.keep(None);
        }
        done
    }

    /// Whether one is kept.
    pub(crate) fn holds(&self) -> bool {
        self.get().is_some()
    }

    fn get(&self) -> Option<SecretString> {
        let word = self.word.lock().unwrap_or_else(PoisonError::into_inner);
        word.clone()
    }
}

/// What a script says is at a path: nothing, or a file of this size and time.
fn seen(line: &str) -> Result<Option<Stamp>, RemoteError> {
    let mut words = line.split(' ');
    let kind = words.next();
    let mut number = || words.next().and_then(|word| word.parse::<i64>().ok());
    match kind {
        Some("n") => Ok(None),
        // A folder, or something else that is no file.
        Some("o") => Err(RemoteError::AlreadyExists),
        Some("f") => {
            let size = number().and_then(|size| u64::try_from(size).ok());
            let size = size.ok_or_else(|| unclear(line))?;
            Ok(Some(Stamp {
                size,
                modified: number(),
            }))
        }
        _ => Err(unclear(line)),
    }
}

fn unclear(line: &str) -> RemoteError {
    RemoteError::Protocol(format!("unexpected answer: {line}"))
}

/// Copies the file of `job` with `sudo`. A lost connection ends it: what was half written
/// is removed by the script, and the user can try again.
pub(crate) async fn transfer(
    connection: Arc<Connection>,
    job: Job,
    word: Arc<RootWord>,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    control.enter(Phase::Running);
    match job {
        Job::Upload {
            from,
            to,
            replace,
            keep,
            ..
        } => {
            let upload = write::RootUpload {
                from,
                to,
                replace,
                keep,
            };
            write::write(connection, upload, word, control).await
        }
        Job::Download { from, to, .. } => read::read(connection, &from, &to, word, control).await,
    }
}

impl Connection {
    /// Follows a file as root, like [`Connection::follow`].
    pub(crate) async fn follow_as_root(
        self: Arc<Self>,
        path: &RemotePath,
        word: Arc<RootWord>,
    ) -> Result<Execution, RemoteError> {
        let words = vec![path.as_str().to_owned()];
        let script = talk::enter(self, FOLLOW, words, word).await?;
        Ok(script.into_execution())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_with_a_line_break_is_not_kept() {
        let word = RootWord::default();

        assert!(!word.keep(Some("two\nlines".into())));
        assert!(!word.holds());
        assert!(word.keep(Some("p ss '!".into())));
        assert!(word.holds());
        assert!(word.keep(None) && !word.holds());
    }

    #[test]
    fn what_is_at_a_path_is_read_from_the_line() {
        let file = Stamp {
            size: 12,
            modified: Some(34),
        };

        assert_eq!(seen("f 12 34").unwrap(), Some(file));
        assert_eq!(seen("n").unwrap(), None);
        assert!(matches!(seen("o"), Err(RemoteError::AlreadyExists)));
        assert!(seen("f x 1").is_err());
        assert!(seen("Sorry").is_err());
    }
}

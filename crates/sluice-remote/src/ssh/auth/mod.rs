//! Proving who we are, in as many steps as the server asks for.

mod agent;
mod key_file;
mod keyboard;

use std::path::PathBuf;

use russh::client::{AuthResult, Handle};
use russh::keys::PrivateKey;
use russh::{MethodKind, MethodSet};
use secrecy::{ExposeSecret, SecretString};
use sluice_core::AgentKey;

use super::{host_key::HostKeyCheck, socket::Watch};
use crate::{Question, Questions, RemoteError};

pub use agent::HeldKey;
use agent::Keyring;
pub(crate) use agent::held_keys;

/// No server needs more steps than this; a longer chain means something is wrong.
const MAX_STEPS: usize = 8;

/// How to prove who we are.
#[derive(Debug, Clone)]
pub enum Credential {
    /// A password.
    Password(SecretString),
    /// A private key file, optionally protected by a passphrase.
    KeyFile {
        /// Path of the key file. The key stays there, it is never copied.
        path: PathBuf,
        /// Passphrase of the key, if it has one.
        passphrase: Option<SecretString>,
    },
    /// A key that an SSH agent holds.
    Agent {
        /// The only key to try; the agent's keys in turn without one.
        key: Option<AgentKey>,
    },
}

/// The key to show the server, where the login has one.
enum Proof {
    File(Box<PrivateKey>),
    Agent(Keyring),
}

/// What came of one way to log in.
enum Step {
    Done,
    /// Accepted, and more is wanted.
    More(MethodSet),
    /// Not accepted. `tried` is false where the server did not even ask anything, so that
    /// nothing was tried yet.
    Refused {
        tried: bool,
    },
}

impl From<AuthResult> for Step {
    fn from(result: AuthResult) -> Self {
        match result {
            AuthResult::Success => Self::Done,
            AuthResult::Failure {
                remaining_methods,
                partial_success: true,
            } => Self::More(remaining_methods),
            AuthResult::Failure { .. } => Self::Refused { tried: true },
        }
    }
}

/// One login on one connection.
struct Login<'a> {
    handle: &'a mut Handle<HostKeyCheck>,
    watch: &'a Watch,
    user: &'a str,
    questions: &'a Questions,
    /// The password of the account, where it is known.
    password: Option<&'a SecretString>,
    /// The known password has been typed into a question of the server.
    filled: bool,
    /// The user has answered a question.
    answered: bool,
}

/// Logs in. Returns whether the user had to answer anything, as a further connection would
/// then ask again.
pub(super) async fn authenticate(
    handle: &mut Handle<HostKeyCheck>,
    watch: &Watch,
    user: &str,
    credential: &Credential,
    questions: &Questions,
) -> Result<bool, RemoteError> {
    let (password, proof) = match credential {
        Credential::Password(password) => (Some(password), None),
        Credential::KeyFile { path, passphrase } => {
            let key = key_file::load(path, passphrase.as_ref())?;
            (None, Some(Proof::File(Box::new(key))))
        }
        Credential::Agent { key } => {
            let ring = Keyring::read(agent::running().await).await?;
            (None, Some(Proof::Agent(ring.only(key.as_ref())?)))
        }
    };
    let mut login = Login {
        handle,
        watch,
        user,
        questions,
        password,
        filled: false,
        answered: false,
    };
    login.run(proof).await?;
    Ok(login.answered)
}

/// The way to take next of those the server still accepts. A key comes first, and typing
/// into the server's own questions before the plain password, as `OpenSSH` does.
fn next_method(remaining: &MethodSet, has_key: bool, used: &MethodSet) -> Option<MethodKind> {
    let order = [
        has_key.then_some(MethodKind::PublicKey),
        Some(MethodKind::KeyboardInteractive),
        Some(MethodKind::Password),
    ];
    order
        .into_iter()
        .flatten()
        .find(|method| remaining.contains(method) && !used.contains(method))
}

impl Login<'_> {
    async fn run(&mut self, mut proof: Option<Proof>) -> Result<(), RemoteError> {
        // Asking without proof is how a server is made to say what it accepts.
        let first = self
            .handle
            .authenticate_none(self.user)
            .await
            .map_err(lost)?;
        let mut remaining = match first {
            AuthResult::Success => return Ok(()),
            AuthResult::Failure {
                remaining_methods, ..
            } => remaining_methods,
        };
        let mut used = MethodSet::empty();
        for _ in 0..MAX_STEPS {
            let Some(method) = next_method(&remaining, proof.is_some(), &used) else {
                break;
            };
            used.push(method);
            let step = match method {
                MethodKind::PublicKey => match proof.take() {
                    Some(Proof::File(key)) => key_file::offer(self.handle, self.user, *key).await?,
                    Some(Proof::Agent(ring)) => ring.offer(self.handle, self.user).await?,
                    None => break,
                },
                MethodKind::KeyboardInteractive => self.by_keyboard().await?,
                _ => self.by_password().await?,
            };
            match step {
                Step::Done => return Ok(()),
                Step::More(next) => {
                    remaining = next;
                    used = MethodSet::empty();
                }
                // A second attempt would only count twice against a lock-out.
                Step::Refused { tried: true } => break,
                Step::Refused { tried: false } => {}
            }
        }
        Err(self.refusal())
    }

    /// The plain password, asked for where none is known.
    async fn by_password(&mut self) -> Result<Step, RemoteError> {
        let typed;
        let password = if let Some(password) = self.password {
            password
        } else {
            typed = self.ask(Question::Password).await?;
            typed.first().ok_or(RemoteError::Cancelled)?
        };
        let result = self
            .handle
            .authenticate_password(self.user, password.expose_secret())
            .await
            .map_err(lost)?;
        Ok(result.into())
    }

    /// Waits for the user, unless the server gives up first.
    async fn ask(&mut self, question: Question) -> Result<Vec<SecretString>, RemoteError> {
        // While russh waits for the answers to the server's questions it reads nothing, so
        // the socket is watched instead. Otherwise the handle ends with the connection.
        let deaf = matches!(question, Question::Server { .. });
        let (handle, watch) = (&mut *self.handle, self.watch);
        let gone = async move {
            if deaf {
                watch.hung_up().await;
            } else {
                // How it ended does not matter here.
                handle.await.ok();
            }
        };
        let answers = tokio::select! {
            biased;
            () = gone => return Err(RemoteError::HungUp),
            answers = self.questions.ask(question) => answers?,
        };
        self.answered = true;
        Ok(answers)
    }

    fn refusal(&self) -> RemoteError {
        if self.answered {
            RemoteError::AnswerRejected
        } else {
            RemoteError::AuthRejected
        }
    }
}

fn lost(error: impl std::fmt::Display) -> RemoteError {
    RemoteError::Protocol(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(methods: &[MethodKind]) -> MethodSet {
        MethodSet::from(methods)
    }

    #[test]
    fn a_key_comes_first_then_typing_then_the_password() {
        use MethodKind::{KeyboardInteractive, Password, PublicKey};
        let all = set(&[Password, PublicKey, KeyboardInteractive]);
        let none = MethodSet::empty();

        assert_eq!(next_method(&all, true, &none), Some(PublicKey));
        assert_eq!(next_method(&all, false, &none), Some(KeyboardInteractive));
        let typed = set(&[KeyboardInteractive]);
        assert_eq!(next_method(&all, false, &typed), Some(Password));
        assert_eq!(next_method(&all, false, &all), None);
        assert_eq!(next_method(&set(&[PublicKey]), false, &none), None);
        // A server may want the password before the key.
        assert_eq!(next_method(&set(&[Password]), true, &none), Some(Password));
    }

    #[test]
    fn a_wrong_password_is_one_attempt() {
        let failed = |partial_success| AuthResult::Failure {
            remaining_methods: set(&[MethodKind::Password]),
            partial_success,
        };
        assert!(matches!(
            Step::from(failed(false)),
            Step::Refused { tried: true }
        ));
        assert!(matches!(Step::from(failed(true)), Step::More(_)));
    }
}

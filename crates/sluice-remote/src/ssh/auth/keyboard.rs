//! `keyboard-interactive`: the server asks, and the password or the user answers.

use russh::client::{KeyboardInteractiveAuthResponse as Response, Prompt as Asks};
use secrecy::{ExposeSecret, SecretString};
use sluice_core::{asks_for_password, server_message, server_prompt, split_prompt};

use super::{Login, Step, lost};
use crate::{Prompt, Question, RemoteError};

/// A server that asks more often than this is not going to stop.
const MAX_ROUNDS: usize = 10;
/// No login needs more fields than this at once.
const MAX_PROMPTS: usize = 8;

impl Login<'_> {
    pub(super) async fn by_keyboard(&mut self) -> Result<Step, RemoteError> {
        let mut reply = self
            .handle
            .authenticate_keyboard_interactive_start(self.user, None::<String>)
            .await
            .map_err(lost)?;
        let mut tried = false;
        for _ in 0..MAX_ROUNDS {
            let (name, instructions, prompts) = match reply {
                Response::Success => return Ok(Step::Done),
                Response::Failure {
                    remaining_methods,
                    partial_success: true,
                } => return Ok(Step::More(remaining_methods)),
                Response::Failure { .. } => return Ok(Step::Refused { tried }),
                Response::InfoRequest {
                    name,
                    instructions,
                    prompts,
                } => (name, instructions, prompts),
            };
            tried |= !prompts.is_empty();
            let heading = format!("{name}\n{instructions}");
            let answers = self.answers(heading, prompts).await?;
            reply = self
                .handle
                .authenticate_keyboard_interactive_respond(answers)
                .await
                // A server that hangs up after an answer did not like it.
                .map_err(|error| {
                    if self.answered {
                        RemoteError::AnswerRejected
                    } else {
                        lost(error)
                    }
                })?;
        }
        Err(lost("the server asks without end"))
    }

    /// One answer for each prompt: the known password where it is plainly asked for, once
    /// in a login, and what the user types for everything else. `heading` is what the
    /// server says before its prompts.
    async fn answers(
        &mut self,
        mut heading: String,
        prompts: Vec<Asks>,
    ) -> Result<Vec<String>, RemoteError> {
        if prompts.len() > MAX_PROMPTS {
            return Err(lost("the server asks too much at once"));
        }
        let mut answers: Vec<Option<SecretString>> = Vec::new();
        let mut open = Vec::new();
        for asks in prompts {
            let password = self.password.filter(|_| {
                !self.filled && !asks.echo && asks_for_password(&asks.prompt, self.user)
            });
            self.filled |= password.is_some();
            if password.is_none() {
                let (before, question) = split_prompt(&asks.prompt);
                heading = format!("{heading}\n{before}");
                open.push(Prompt {
                    label: server_prompt(question),
                    hidden: !asks.echo,
                });
            }
            answers.push(password.cloned());
        }
        let typed = if open.is_empty() {
            Vec::new()
        } else {
            let question = Question::Server {
                message: server_message(&heading),
                prompts: open,
            };
            self.ask(question).await?
        };
        let mut typed = typed.into_iter();
        answers
            .into_iter()
            .map(|known| {
                let answer = known.or_else(|| typed.next());
                let answer = answer.ok_or(RemoteError::Cancelled)?;
                Ok(answer.expose_secret().to_owned())
            })
            .collect()
    }
}

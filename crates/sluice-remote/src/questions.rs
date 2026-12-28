//! What a server asks while logging in, and the way the answers get back.

use secrecy::SecretString;
use tokio::sync::{mpsc, oneshot};

use crate::RemoteError;

/// One thing a server asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// The server's words, cleaned; may be empty.
    pub label: String,
    /// What is typed must not be read over a shoulder.
    pub hidden: bool,
}

/// What only the user can answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    /// The server's own questions.
    Server {
        /// What it says before them, cleaned; may be empty.
        message: String,
        /// One field each.
        prompts: Vec<Prompt>,
    },
    /// The server wants a password as a further step, and none is known.
    Password,
}

/// Takes the answers, one for each field. Dropping it ends the login.
#[derive(Debug)]
pub struct Reply(oneshot::Sender<Vec<SecretString>>);

impl Reply {
    /// Hands the answers to the login.
    pub fn answer(self, answers: Vec<SecretString>) {
        // Fails only if the login has ended meanwhile, which the connection reports.
        let _ = self.0.send(answers);
    }

    /// Whether nobody waits for the answers any more.
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        self.0.is_closed()
    }
}

/// Where a login puts its questions.
#[derive(Debug, Clone)]
pub struct Questions(Option<mpsc::UnboundedSender<(Question, Reply)>>);

/// The questions as they arrive. Works on any executor.
#[derive(Debug)]
pub struct Asked(mpsc::UnboundedReceiver<(Question, Reply)>);

impl Asked {
    /// The next question, or `None` once the login is over.
    pub async fn next(&mut self) -> Option<(Question, Reply)> {
        self.0.recv().await
    }
}

impl Questions {
    /// Both ends of the way to the user.
    #[must_use]
    pub fn channel() -> (Self, Asked) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self(Some(sender)), Asked(receiver))
    }

    /// For logins nobody watches: a server that asks then counts as refusing.
    #[must_use]
    pub fn nobody() -> Self {
        Self(None)
    }

    /// Puts `question` to the user and waits for the answers.
    ///
    /// # Errors
    ///
    /// [`RemoteError::Cancelled`] if the user does not answer, and
    /// [`RemoteError::AuthRejected`] if there is nobody to ask.
    pub async fn ask(&self, question: Question) -> Result<Vec<SecretString>, RemoteError> {
        let Some(sender) = &self.0 else {
            return Err(RemoteError::AuthRejected);
        };
        let (reply, answers) = oneshot::channel();
        sender
            .send((question, Reply(reply)))
            .map_err(|_| RemoteError::Cancelled)?;
        answers.await.map_err(|_| RemoteError::Cancelled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_dropped_question_cancels_and_nobody_refuses() {
        let (questions, mut asked) = Questions::channel();
        let answered = tokio::spawn(async move { questions.ask(Question::Password).await });
        let (question, reply) = asked.next().await.expect("a question");
        assert_eq!(question, Question::Password);
        drop(reply);
        let outcome = answered.await.expect("task");
        assert!(matches!(outcome, Err(RemoteError::Cancelled)));

        let outcome = Questions::nobody().ask(Question::Password).await;
        assert!(matches!(outcome, Err(RemoteError::AuthRejected)));
    }
}

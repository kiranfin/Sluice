//! The questions a server asks while logging in, and what comes of them.

use gpui_kit::Context;
use secrecy::SecretString;
use sluice_core::Login;
use sluice_remote::{Asked, Gate, Question, Reply};

use super::{Phase, SecretKind, Session};

/// A login that the user was asked about did not work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setback {
    /// The server did not take what was answered.
    Rejected,
    /// The server ended the connection while its question was open.
    HungUp {
        /// The user has read that.
        noticed: bool,
    },
}

impl Session {
    /// Counts the questions, so that views notice a new one.
    #[must_use]
    pub fn round(&self) -> u64 {
        self.round
    }

    /// Puts the questions of the login that is under way on screen.
    pub(super) fn hear(&self, mut asked: Asked, cx: &mut Context<Self>) {
        let attempt = self.attempt;
        cx.spawn(async move |this, cx| {
            while let Some((question, reply)) = asked.next().await {
                let put = this.update(cx, |this, cx| this.put(attempt, question, reply, cx));
                // The session is gone when the window closes.
                if put.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn put(&mut self, attempt: u64, question: Question, reply: Reply, cx: &mut Context<Self>) {
        // Dropping a question of a login that nobody follows any more ends that login.
        if attempt != self.attempt || reply.is_abandoned() {
            return;
        }
        self.round += 1;
        self.reply = Some(reply);
        self.enter(Phase::Asks(question), cx);
    }

    /// Hands the answers to the server.
    pub fn answer(&mut self, answers: Vec<SecretString>, cx: &mut Context<Self>) {
        if let Some(reply) = self.reply.take() {
            reply.answer(answers);
            self.enter(Phase::Connecting, cx);
        }
    }

    /// Logs in once more, with what was typed last or saved.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        // A jump host that is gone has to be logged in to again first.
        if self.gate.as_ref().is_some_and(Gate::is_lost)
            && let Some(id) = self.server.clone()
        {
            return self.connect(id, cx);
        }
        self.attempt += 1;
        self.log_in(cx);
    }

    /// Whether another password could make a difference.
    #[must_use]
    pub fn takes_password(&self) -> bool {
        self.asking()
            .is_some_and(|server| server.login == Login::Password)
    }

    /// Asks for the password before the next try.
    pub fn other_password(&mut self, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.typed = None;
        self.ask(SecretKind::Password, false, cx);
    }

    /// The user has read that the server did not wait.
    pub fn notice_hang_up(&mut self, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Setback(Setback::HungUp { .. })) {
            self.enter(Phase::Setback(Setback::HungUp { noticed: true }), cx);
        }
    }
}

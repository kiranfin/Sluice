//! The way to a connected server: check the key, find the secret, log in.

mod login;
mod questions;
mod way;

use std::sync::Arc;

use gpui_kit::{Context, Entity, SharedString};
use sluice_core::{HostKey, Previous, ServerId, ServerProfile};
use sluice_remote::{Gate, Identity, Question, RemoteFs, Reply};

use super::Catalog;
use crate::services::Services;

use login::Typed;
pub use questions::Setback;

/// Which secret Sluice needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    /// The password of the account.
    Password,
    /// The passphrase of the key file.
    Passphrase,
}

/// A question for a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretRequest {
    /// What is needed.
    pub kind: SecretKind,
    /// The last one was wrong.
    pub rejected: bool,
    /// Whether it may be saved.
    pub can_remember: bool,
}

/// How far the connection has come.
#[derive(Clone)]
pub enum Phase {
    /// No server chosen.
    Idle,
    /// Waiting for the network.
    Connecting,
    /// The user has to judge a key never seen before.
    UnknownKey(HostKey),
    /// The server proves itself differently than before. Nothing was sent.
    ChangedKey {
        /// What it showed until now.
        previous: Previous,
        /// What the server presents now.
        presented: HostKey,
        /// The user says to have checked the new key.
        confirmed: bool,
    },
    /// A password or passphrase is missing.
    NeedsSecret(SecretRequest),
    /// The server asks something that only the user knows.
    Asks(Question),
    /// A login that the user was asked about did not work.
    Setback(Setback),
    /// Something about how a server is set up, or about the SSH agent, is in the way.
    Trouble {
        /// Why.
        message: SharedString,
        /// The saved server whose settings could help.
        edit: Option<ServerId>,
        /// Another try could help.
        again: bool,
    },
    /// Files can be listed.
    Connected(Arc<dyn RemoteFs>),
    /// The message says why.
    Failed(SharedString),
}

/// The connection of one tab.
pub struct Session {
    services: Services,
    catalog: Entity<Catalog>,
    server: Option<ServerId>,
    /// The jump hosts and the server, as they were saved when connecting started.
    way: Vec<ServerProfile>,
    /// The server of the way that is being dealt with.
    step: usize,
    /// The way through the jump hosts that are logged in to.
    gate: Option<Gate>,
    phase: Phase,
    /// What the server has to prove to be before a password goes to it.
    trusted: Option<Identity>,
    attempt: u64,
    /// Takes the answers to the question on screen; dropping it ends that login.
    reply: Option<Reply>,
    /// Counts the questions, so that views notice a new one.
    round: u64,
    /// What the user last typed, for another try at this login.
    typed: Option<Typed>,
}

impl Session {
    /// A session with no server.
    #[must_use]
    pub fn new(services: Services, catalog: Entity<Catalog>) -> Self {
        Self {
            services,
            catalog,
            server: None,
            way: Vec::new(),
            step: 0,
            gate: None,
            phase: Phase::Idle,
            trusted: None,
            attempt: 0,
            reply: None,
            round: 0,
            typed: None,
        }
    }

    /// How far the connection has come.
    #[must_use]
    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    /// Counts the connections, so that views notice a new one.
    #[must_use]
    pub fn attempt(&self) -> u64 {
        self.attempt
    }

    /// The id of the chosen server, also after it has been removed.
    #[must_use]
    pub fn chosen(&self) -> Option<&ServerId> {
        self.server.as_ref()
    }

    /// Whether the server can be reached. A shared connection that is gone cannot, although
    /// its folders stay on screen.
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(&self.phase, Phase::Connected(files) if !files.login_is_lost())
    }

    /// Whether it is connected or on the way there.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        !matches!(
            self.phase,
            Phase::Idle
                | Phase::Failed(_)
                | Phase::Trouble { .. }
                | Phase::Setback(Setback::Rejected | Setback::HungUp { noticed: true })
        )
    }

    /// Whether the connection waits for an answer of the user.
    #[must_use]
    pub fn awaits_user(&self) -> bool {
        matches!(
            self.phase,
            Phase::UnknownKey(_)
                | Phase::ChangedKey { .. }
                | Phase::NeedsSecret(_)
                | Phase::Asks(_)
                | Phase::Setback(Setback::HungUp { noticed: false })
        )
    }

    /// Chooses a server without connecting to it.
    pub fn choose(&mut self, id: ServerId, cx: &mut Context<Self>) {
        self.server = Some(id);
        cx.notify();
    }

    /// The chosen server.
    #[must_use]
    pub fn server<'a>(&self, cx: &'a gpui_kit::App) -> Option<&'a ServerProfile> {
        self.catalog.read(cx).server(self.server.as_ref()?)
    }

    fn profile(&self, cx: &Context<Self>) -> Option<ServerProfile> {
        self.server(cx).cloned()
    }

    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        if !matches!(phase, Phase::Asks(_)) {
            self.reply = None;
        }
        self.phase = phase;
        cx.notify();
    }

    /// Starts a new connection, dropping the current one.
    pub fn connect(&mut self, id: ServerId, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.server = Some(id);
        self.forget_way();
        let Some(server) = self.profile(cx) else {
            return self.enter(Phase::Idle, cx);
        };
        self.set_out(&server, cx);
    }

    /// Gives up on the current server. It stays chosen, so that it can be opened again.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.forget_way();
        self.enter(Phase::Idle, cx);
    }

    /// Drops what only counted for the login that is over.
    fn forget_way(&mut self) {
        // What still holds the old connection gets no root rights with it any more.
        if let Phase::Connected(files) = &self.phase {
            files.root_password(None);
        }
        self.way.clear();
        self.step = 0;
        self.gate = None;
        self.trusted = None;
        self.typed = None;
    }
}

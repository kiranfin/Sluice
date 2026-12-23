//! The way to a connected server: check the key, find the secret, log in.

mod login;

use std::sync::Arc;

use gpui_kit::{Context, Entity, SharedString};
use sluice_core::{HostKey, KnownHost, Protocol, ServerId, ServerProfile, Trust};
use sluice_remote::{RemoteError, RemoteFs};

use super::{Catalog, now};
use crate::{services::Services, strings};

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
    /// The key differs from the trusted one. Nothing was sent.
    ChangedKey {
        /// What was trusted.
        known: KnownHost,
        /// What the server presents now.
        presented: HostKey,
        /// The user says to have checked the new key.
        confirmed: bool,
    },
    /// A password or passphrase is missing.
    NeedsSecret(SecretRequest),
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
    phase: Phase,
    trusted: Option<HostKey>,
    attempt: u64,
}

impl Session {
    /// A session with no server.
    #[must_use]
    pub fn new(services: Services, catalog: Entity<Catalog>) -> Self {
        Self {
            services,
            catalog,
            server: None,
            phase: Phase::Idle,
            trusted: None,
            attempt: 0,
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

    /// Whether it is connected or on the way there.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        !matches!(self.phase, Phase::Idle | Phase::Failed(_))
    }

    /// Whether the connection waits for an answer of the user.
    #[must_use]
    pub fn awaits_user(&self) -> bool {
        matches!(
            self.phase,
            Phase::UnknownKey(_) | Phase::ChangedKey { .. } | Phase::NeedsSecret(_)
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
        self.phase = phase;
        cx.notify();
    }

    /// Starts a new connection, dropping the current one.
    pub fn connect(&mut self, id: ServerId, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.server = Some(id);
        self.trusted = None;
        let Some(server) = self.profile(cx) else {
            return self.enter(Phase::Idle, cx);
        };
        if server.protocol != Protocol::Sftp {
            return self.enter(Phase::Failed(strings::PROTOCOL_LATER.into()), cx);
        }
        self.enter(Phase::Connecting, cx);
        let attempt = self.attempt;
        let key = self.services.connector.host_key(server.host, server.port);
        cx.spawn(async move |this, cx| {
            let key = key.await;
            // The session is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.judge_key(attempt, key, cx))
                .ok();
        })
        .detach();
    }

    fn judge_key(
        &mut self,
        attempt: u64,
        key: Result<HostKey, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        let Some(server) = self.profile(cx).filter(|_| attempt == self.attempt) else {
            return;
        };
        let key = match key {
            Ok(key) => key,
            Err(error) => return self.fail(&error, cx),
        };
        let trust = self
            .catalog
            .read(cx)
            .check_key(&server.host, server.port, &key);
        match trust {
            None => self.enter(Phase::Failed(strings::KEYS_UNREADABLE.into()), cx),
            Some(Trust::Unknown) => self.enter(Phase::UnknownKey(key), cx),
            Some(Trust::Changed(known)) => {
                let presented = key;
                let phase = Phase::ChangedKey {
                    known,
                    presented,
                    confirmed: false,
                };
                self.enter(phase, cx);
            }
            Some(Trust::Trusted) => {
                self.trusted = Some(key);
                self.log_in(cx);
            }
        }
    }

    /// Ticks or clears "I have checked the new key".
    pub fn toggle_confirmed(&mut self, cx: &mut Context<Self>) {
        if let Phase::ChangedKey { confirmed, .. } = &mut self.phase {
            *confirmed = !*confirmed;
            cx.notify();
        }
    }

    /// The user accepts the key on screen: remember it and log in.
    pub fn trust(&mut self, cx: &mut Context<Self>) {
        let key = match &self.phase {
            Phase::UnknownKey(key) => key.clone(),
            Phase::ChangedKey {
                presented,
                confirmed: true,
                ..
            } => presented.clone(),
            _ => return,
        };
        let Some(server) = self.profile(cx) else {
            return;
        };
        self.catalog.update(cx, |catalog, cx| {
            catalog.trust(&server.host, server.port, key.clone(), now(), cx);
        });
        self.trusted = Some(key);
        self.log_in(cx);
    }

    /// Gives up on the current server. It stays chosen, so that it can be opened again.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) {
        self.attempt += 1;
        self.trusted = None;
        self.enter(Phase::Idle, cx);
    }

    fn fail(&mut self, error: &RemoteError, cx: &mut Context<Self>) {
        tracing::warn!(%error, "connection failed");
        self.enter(Phase::Failed(strings::remote_error(error)), cx);
    }
}

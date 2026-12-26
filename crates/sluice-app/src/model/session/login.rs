//! From a trusted key to an open connection.

use std::sync::Arc;

use gpui_kit::Context;
use secrecy::SecretString;
use sluice_core::{Login, Protocol, ServerProfile};
use sluice_remote::{Identity, Questions, RemoteError, RemoteFs, ssh::Credential};

use super::{Phase, SecretKind, SecretRequest, Session, Setback, now, target};
use crate::strings;

/// A secret the user typed for this login.
#[derive(Clone)]
pub(super) struct Typed {
    secret: SecretString,
    /// Save it once the login works.
    remember: bool,
}

impl Session {
    /// Logs in with what was typed or is saved, or asks for what is missing.
    pub(super) fn log_in(&mut self, cx: &mut Context<Self>) {
        let Some(server) = self.profile(cx) else {
            return;
        };
        if let Login::Agent { key } = &server.login
            && server.protocol == Protocol::Sftp
        {
            // Nothing secret is saved for it.
            return self.try_login(Credential::Agent { key: key.clone() }, cx);
        }
        // FTP knows no key files, but an imported server may name one.
        let key = match &server.login {
            Login::KeyFile { path } if server.protocol == Protocol::Sftp => Some(path.clone()),
            _ => None,
        };
        let saved = server.login == Login::Password || key.is_some();
        let typed = self.typed.as_ref().map(|typed| typed.secret.clone());
        let secret = typed.or_else(|| saved.then(|| self.saved_secret(&server)).flatten());
        match (key, secret) {
            (Some(path), passphrase) => {
                self.try_login(Credential::KeyFile { path, passphrase }, cx);
            }
            (None, Some(password)) => self.try_login(Credential::Password(password), cx),
            (None, None) => self.ask(SecretKind::Password, false, cx),
        }
    }

    fn saved_secret(&self, server: &ServerProfile) -> Option<SecretString> {
        self.services
            .secrets
            .get(&server.id)
            .unwrap_or_else(|error| {
                // The user is asked instead.
                tracing::error!(%error, "reading a saved secret failed");
                None
            })
    }

    pub(super) fn ask(&mut self, kind: SecretKind, rejected: bool, cx: &mut Context<Self>) {
        let can_remember = self
            .server(cx)
            .is_some_and(|server| server.login != Login::Ask);
        let request = SecretRequest {
            kind,
            rejected,
            can_remember,
        };
        self.enter(Phase::NeedsSecret(request), cx);
    }

    /// The answer to the question for a secret.
    pub fn submit_secret(&mut self, secret: SecretString, remember: bool, cx: &mut Context<Self>) {
        let Phase::NeedsSecret(request) = self.phase else {
            return;
        };
        let remember = remember && request.can_remember;
        self.typed = Some(Typed { secret, remember });
        self.log_in(cx);
    }

    fn try_login(&mut self, credential: Credential, cx: &mut Context<Self>) {
        let (Some(server), Some(trusted)) = (self.profile(cx), self.trusted.clone()) else {
            return;
        };
        self.enter(Phase::Connecting, cx);
        let attempt = self.attempt;
        let with_key = !matches!(credential, Credential::Password(_));
        let (questions, asked) = Questions::channel();
        let connecting =
            self.services
                .connector
                .connect(target(&server), trusted, credential, questions);
        self.hear(asked, cx);
        cx.spawn(async move |this, cx| {
            let outcome = connecting.await;
            // The session is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                if this.attempt == attempt {
                    this.arrive(outcome, with_key, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn arrive(
        &mut self,
        outcome: Result<Arc<dyn RemoteFs>, RemoteError>,
        with_key: bool,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            Ok(files) => self.connected(files, cx),
            Err(RemoteError::AnswerRejected) => {
                self.enter(Phase::Setback(Setback::Rejected), cx);
            }
            Err(RemoteError::HungUp) => {
                self.enter(Phase::Setback(Setback::HungUp { noticed: false }), cx);
            }
            Err(RemoteError::AuthRejected) if with_key => {
                self.enter(Phase::Failed(strings::KEY_REJECTED.into()), cx);
            }
            Err(RemoteError::AuthRejected) => self.ask(SecretKind::Password, true, cx),
            Err(RemoteError::PassphraseRequired) => self.ask(SecretKind::Passphrase, false, cx),
            Err(RemoteError::PassphraseRejected) => self.ask(SecretKind::Passphrase, true, cx),
            Err(
                error @ (RemoteError::NoAgent
                | RemoteError::AgentEmpty
                | RemoteError::AgentDeclined),
            ) => self.agent_trouble(&error, false, cx),
            Err(
                error @ (RemoteError::AgentKeyMissing(_) | RemoteError::AgentKeysRejected { .. }),
            ) => self.agent_trouble(&error, true, cx),
            // The key changed between looking and logging in: look again.
            Err(RemoteError::HostKeyChanged { .. }) => {
                if let Some(id) = self.server.clone() {
                    self.connect(id, cx);
                }
            }
            Err(error) => self.fail(&error, cx),
        }
    }

    fn agent_trouble(&mut self, error: &RemoteError, edit: bool, cx: &mut Context<Self>) {
        tracing::warn!(%error, "login with the SSH agent failed");
        let message = strings::remote_error(error);
        self.enter(Phase::AgentTrouble { message, edit }, cx);
    }

    fn connected(&mut self, files: Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        let Some(id) = self.server.clone() else {
            return;
        };
        if let Some(Typed {
            secret,
            remember: true,
        }) = self.typed.take()
            && let Err(error) = self.services.secrets.set(&id, &secret)
        {
            tracing::error!(%error, "saving the secret failed");
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
        let certified = self
            .server(cx)
            .filter(|_| self.trusted == Some(Identity::Certified))
            .map(|server| (server.host.clone(), server.port));
        self.catalog.update(cx, |catalog, cx| {
            catalog.touch(&id, now(), cx);
            if let Some((host, port)) = certified {
                catalog.certify(&host, port, now(), cx);
            }
        });
        self.enter(Phase::Connected(files), cx);
    }
}

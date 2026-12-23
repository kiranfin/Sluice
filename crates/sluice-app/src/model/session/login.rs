//! From a trusted key to an open connection.

use std::sync::Arc;

use gpui_kit::Context;
use secrecy::SecretString;
use sluice_core::{Login, Protocol, ServerProfile};
use sluice_remote::{Identity, RemoteError, RemoteFs, ssh::Credential};

use super::{Phase, SecretKind, SecretRequest, Session, now, target};
use crate::strings;

impl Session {
    /// Logs in with what is saved, or asks for what is missing.
    pub(super) fn log_in(&mut self, cx: &mut Context<Self>) {
        let Some(server) = self.profile(cx) else {
            return;
        };
        match &server.login {
            // FTP knows no key files, but an imported server may name one.
            Login::KeyFile { .. } if server.protocol != Protocol::Sftp => {
                self.ask(SecretKind::Password, false, cx);
            }
            Login::Ask => self.ask(SecretKind::Password, false, cx),
            Login::Password => match self.saved_secret(&server) {
                Some(password) => self.try_login(Credential::Password(password), None, cx),
                None => self.ask(SecretKind::Password, false, cx),
            },
            Login::KeyFile { path } => {
                let credential = Credential::KeyFile {
                    path: path.clone(),
                    passphrase: self.saved_secret(&server),
                };
                self.try_login(credential, None, cx);
            }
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

    fn ask(&mut self, kind: SecretKind, rejected: bool, cx: &mut Context<Self>) {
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
        let Some(server) = self.profile(cx) else {
            return;
        };
        let credential = match (&server.login, request.kind) {
            (Login::KeyFile { path }, SecretKind::Passphrase) => Credential::KeyFile {
                path: path.clone(),
                passphrase: Some(secret.clone()),
            },
            _ => Credential::Password(secret.clone()),
        };
        let keep = (remember && request.can_remember).then_some(secret);
        self.try_login(credential, keep, cx);
    }

    /// Connects; `keep` is saved only if the login works.
    fn try_login(
        &mut self,
        credential: Credential,
        keep: Option<SecretString>,
        cx: &mut Context<Self>,
    ) {
        let (Some(server), Some(trusted)) = (self.profile(cx), self.trusted.clone()) else {
            return;
        };
        self.enter(Phase::Connecting, cx);
        let attempt = self.attempt;
        let with_key = matches!(credential, Credential::KeyFile { .. });
        let connecting = self
            .services
            .connector
            .connect(target(&server), trusted, credential);
        cx.spawn(async move |this, cx| {
            let outcome = connecting.await;
            // The session is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                if this.attempt == attempt {
                    this.arrive(outcome, keep, with_key, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn arrive(
        &mut self,
        outcome: Result<Arc<dyn RemoteFs>, RemoteError>,
        keep: Option<SecretString>,
        with_key: bool,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            Ok(files) => self.connected(files, keep, cx),
            Err(RemoteError::AuthRejected) if with_key => {
                self.enter(Phase::Failed(strings::KEY_REJECTED.into()), cx);
            }
            Err(RemoteError::AuthRejected) => self.ask(SecretKind::Password, true, cx),
            Err(RemoteError::PassphraseRequired) => self.ask(SecretKind::Passphrase, false, cx),
            Err(RemoteError::PassphraseRejected) => self.ask(SecretKind::Passphrase, true, cx),
            // The key changed between looking and logging in: look again.
            Err(RemoteError::HostKeyChanged { .. }) => {
                if let Some(id) = self.server.clone() {
                    self.connect(id, cx);
                }
            }
            Err(error) => self.fail(&error, cx),
        }
    }

    fn connected(
        &mut self,
        files: Arc<dyn RemoteFs>,
        keep: Option<SecretString>,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.server.clone() else {
            return;
        };
        if let Some(secret) = keep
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

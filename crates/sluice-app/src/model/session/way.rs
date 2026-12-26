//! The way to a server: through its jump hosts one after the other, each checked and logged
//! in to like any server.

use gpui_kit::{Context, SharedString};
use sluice_core::{HostAddress, ServerProfile, Trust, route};
use sluice_remote::{Gate, Identity, RemoteError, Target};

use super::{Phase, Session};
use crate::{model::now, strings};

impl Session {
    /// The server that a question on screen is about: a jump host on the way, or the server
    /// itself.
    #[must_use]
    pub fn asking(&self) -> Option<&ServerProfile> {
        self.way.get(self.step)
    }

    /// Where a question stands on a way through jump hosts, for the line above it.
    #[must_use]
    pub fn way_note(&self) -> Option<String> {
        let target = self.way.last()?;
        if self.step + 1 < self.way.len() {
            return Some(strings::on_the_way_to(&target.name));
        }
        self.jump_host().map(strings::reached_over)
    }

    /// The name of the jump host right before the server.
    #[must_use]
    pub fn jump_host(&self) -> Option<&str> {
        let before = self.way.len().checked_sub(2)?;
        self.way.get(before).map(|jump| jump.name.as_str())
    }

    /// Where the server being dealt with is, as its key is remembered.
    fn address(&self) -> Option<HostAddress> {
        HostAddress::of(self.way.iter().take(self.step + 1))
    }

    /// The server being dealt with, seen through the jump hosts before it.
    pub(super) fn target(&self, server: &ServerProfile) -> Target {
        Target {
            protocol: server.protocol,
            host: server.host.clone(),
            port: server.port,
            user: server.user.clone(),
            via: self.gate.clone(),
        }
    }

    /// Finds the way to `server` and starts on it.
    pub(super) fn set_out(&mut self, server: &ServerProfile, cx: &mut Context<Self>) {
        let saved = self.catalog.read(cx).servers();
        let way = route(saved, server).map(|way| way.into_iter().cloned().collect());
        match way {
            Ok(way) => {
                self.way = way;
                self.approach(cx);
            }
            Err(error) => {
                tracing::warn!(?error, "there is no way to the server");
                let phase = Phase::Trouble {
                    message: strings::route_error(error).into(),
                    edit: Some(server.id.clone()),
                    again: false,
                };
                self.enter(phase, cx);
            }
        }
    }

    /// Looks at who the next server of the way is.
    fn approach(&mut self, cx: &mut Context<Self>) {
        let (Some(server), Some(at)) = (self.asking(), self.address()) else {
            return;
        };
        let target = self.target(server);
        self.enter(Phase::Connecting, cx);
        let attempt = self.attempt;
        let known = self.catalog.read(cx).known_key(&at);
        let identity = self.services.connector.identify(target, known);
        cx.spawn(async move |this, cx| {
            let identity = identity.await;
            // The session is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.judge(attempt, identity, cx))
                .ok();
        })
        .detach();
    }

    /// Goes on if there is nothing to ask about who the server is.
    fn judge(
        &mut self,
        attempt: u64,
        identity: Result<Identity, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        let Some(at) = self.address().filter(|_| attempt == self.attempt) else {
            return;
        };
        let key = match identity {
            Ok(Identity::Key(key)) => key,
            Ok(identity) => {
                self.trusted = Some(identity);
                return self.log_in(cx);
            }
            Err(error) => return self.fail(&error, cx),
        };
        match self.catalog.read(cx).check_key(&at, &key) {
            None => self.enter(Phase::Failed(strings::KEYS_UNREADABLE.into()), cx),
            Some(Trust::Unknown) => self.enter(Phase::UnknownKey(key), cx),
            Some(Trust::Changed(previous)) => {
                let presented = key;
                let phase = Phase::ChangedKey {
                    previous,
                    presented,
                    confirmed: false,
                };
                self.enter(phase, cx);
            }
            Some(Trust::Trusted) => {
                self.trusted = Some(Identity::Key(key));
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
        let Some(at) = self.address() else {
            return;
        };
        self.catalog.update(cx, |catalog, cx| {
            catalog.trust(&at, key.clone(), now(), cx);
        });
        self.trusted = Some(Identity::Key(key));
        self.log_in(cx);
    }

    /// A jump host is logged in to: on to the next server.
    pub(super) fn passed(&mut self, gate: Gate, cx: &mut Context<Self>) {
        self.keep_typed(cx);
        self.gate = Some(gate);
        self.trusted = None;
        self.step += 1;
        self.approach(cx);
    }

    /// `message`, naming the jump host it is about if it is about one.
    pub(super) fn at_hop(&self, message: SharedString) -> SharedString {
        match self.asking() {
            Some(jump) if self.step + 1 < self.way.len() => {
                strings::at_jump_host(&jump.name, &message).into()
            }
            _ => message,
        }
    }

    /// Ends the connection with why it did not work.
    pub(super) fn fail(&mut self, error: &RemoteError, cx: &mut Context<Self>) {
        tracing::warn!(%error, "connection failed");
        let phase = self.failure(error);
        // Nothing goes on from here, so the jump hosts are let go.
        self.gate = None;
        self.enter(phase, cx);
    }

    fn failure(&self, error: &RemoteError) -> Phase {
        let before = self.step.checked_sub(1).and_then(|step| self.way.get(step));
        match (error, before, self.asking()) {
            (RemoteError::NoForwarding, Some(jump), Some(server)) => Phase::Trouble {
                message: strings::no_forwarding(&jump.name, &server.name).into(),
                edit: None,
                again: true,
            },
            (RemoteError::JumpUnreachable, Some(jump), Some(server)) => {
                let message = strings::jump_cannot_reach(&jump.name, &server.host, server.port);
                Phase::Trouble {
                    message: message.into(),
                    edit: Some(server.id.clone()),
                    again: true,
                }
            }
            _ => Phase::Failed(self.at_hop(strings::remote_error(error))),
        }
    }
}

//! Pointing the columns at the folders of the server, and away again.

use std::sync::Arc;

use gpui_kit::Context;
use sluice_core::{RemotePath, ServerProfile};
use sluice_remote::RemoteFs;

use super::{Files, side::Side};
use crate::{
    model::{Listing, Phase, Place, Setback, Source},
    strings,
};

impl Files {
    /// Keeps the columns in step with the connection.
    pub(super) fn follow(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let (attempt, phase) = (session.attempt(), session.phase().clone());
        let server = session.server(cx).cloned();
        match phase {
            Phase::Connected(files) if self.shown != Some(attempt) => {
                self.shown = Some(attempt);
                if let Some(server) = server {
                    self.hand_to_comparison(&server, &files, cx);
                    self.open_folders(&server, files, cx);
                }
            }
            Phase::Connected(_) => {}
            other => {
                let again = !matches!(other, Phase::Idle);
                // Connecting anew goes back to where the user was.
                if self.shown.take().is_some() && again {
                    self.resume = self.folders(cx).or(self.resume.take());
                }
                self.forget_work(again, cx);
                self.wait(&other, cx);
            }
        }
        cx.notify();
    }

    fn open_folders(
        &mut self,
        server: &ServerProfile,
        files: Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) {
        let (local, remote_dir) = if let Some((local, remote)) = self.resume.take() {
            (local, Some(remote))
        } else {
            let local = server.local_dir.clone();
            let remote = server.remote_dir.as_deref().map(RemotePath::parse);
            (local.unwrap_or_else(|| self.services.home.clone()), remote)
        };
        self.column(Side::Local, cx).update(cx, |column, cx| {
            column.show(Source::Local, Place::Local(local), cx);
        });
        let remote = self.column(Side::Remote, cx);
        if let Some(folder) = remote_dir {
            let place = Place::Remote(folder);
            remote.update(cx, |column, cx| {
                column.show(Source::Remote(files), place, cx);
            });
            return;
        }
        // Without a saved folder the server says where the account starts.
        let home = files.home();
        let session = self.session.clone();
        let attempt = session.read(cx).attempt();
        cx.spawn(async move |_, cx| {
            let home = home.await.unwrap_or_else(|error| {
                tracing::warn!(%error, "no start folder, using the top folder");
                RemotePath::root()
            });
            cx.update(|cx| {
                if session.read(cx).attempt() == attempt {
                    remote.update(cx, |column, cx| {
                        column.show(Source::Remote(files), Place::Remote(home), cx);
                    });
                }
            });
        })
        .detach();
    }

    /// No connection: this PC stays, the server side says why it is empty.
    fn wait(&self, phase: &Phase, cx: &mut Context<Self>) {
        let listing = match phase {
            Phase::Connecting | Phase::Asks(_) => Listing::Loading,
            Phase::Failed(message) | Phase::Trouble { message, .. } => {
                Listing::Failed(message.clone())
            }
            Phase::Setback(Setback::Rejected) => Listing::Failed(strings::ANSWER_REJECTED.into()),
            Phase::Setback(Setback::HungUp { .. }) => {
                Listing::Failed(strings::LOGIN_EXPIRED.into())
            }
            _ => Listing::Idle,
        };
        self.column(Side::Remote, cx)
            .update(cx, |column, cx| column.clear(listing, cx));
        let server = self.session.read(cx).server(cx);
        let folder = server
            .and_then(|server| server.local_dir.clone())
            .unwrap_or_else(|| self.services.home.clone());
        self.column(Side::Local, cx).update(cx, |column, cx| {
            if column.place().is_none() {
                column.show(Source::Local, Place::Local(folder), cx);
            }
        });
    }

    /// Drops what only made sense for the connection that is gone. `again` if the same
    /// server is being connected to, which a comparison waits for with its ticks.
    fn forget_work(&mut self, again: bool, cx: &mut Context<Self>) {
        self.stop_preparing(cx);
        self.busy = None;
        self.note = None;
        self.question = None;
        self.forget_server_undo();
        if !again {
            self.comparing = None;
        }
        self.drop_permissions();
        self.archive = None;
    }

    /// Forgets the folders, so that the next server starts with its own.
    pub(crate) fn reset(&mut self, cx: &mut Context<Self>) {
        self.resume = None;
        for side in [Side::Local, Side::Remote] {
            self.column(side, cx)
                .update(cx, |column, cx| column.clear(Listing::Idle, cx));
        }
        self.column(Side::Remote, cx)
            .update(cx, |column, _| column.forget_way());
        self.shown = None;
        self.forget_work(false, cx);
        // Its folder belongs to the server that is left.
        self.search = None;
    }
}

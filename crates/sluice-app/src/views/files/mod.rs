//! This PC on the left, the server on the right.

mod column;

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, px,
};
use sluice_core::{RemotePath, ServerProfile};
use sluice_remote::RemoteFs;

use crate::{
    model::{Catalog, Column, Listing, Phase, Place, Session, Source},
    services::Services,
};
use column::ColumnView;

/// The file view. It points both columns at the folders of the connected server.
pub(crate) struct Files {
    services: Services,
    session: Entity<Session>,
    local: Entity<ColumnView>,
    remote: Entity<ColumnView>,
    /// The connection the columns currently show.
    shown: Option<u64>,
}

impl Files {
    pub(crate) fn new(
        services: Services,
        catalog: &Entity<Catalog>,
        session: Entity<Session>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&session, |this, _, cx| this.follow(cx)).detach();
        let mut column = |side| {
            let model = cx.new(|cx| Column::new(catalog.clone(), cx));
            cx.new(|cx| ColumnView::new(side, model, session.clone(), cx))
        };
        let local = column(column::Side::Local);
        let remote = column(column::Side::Remote);
        Self {
            services,
            session,
            local,
            remote,
            shown: None,
        }
    }

    /// Keeps the columns in step with the connection.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let (attempt, phase) = (session.attempt(), session.phase().clone());
        let server = session.server(cx).cloned();
        match phase {
            Phase::Connected(files) if self.shown != Some(attempt) => {
                self.shown = Some(attempt);
                if let Some(server) = server {
                    self.open_folders(&server, files, cx);
                }
            }
            Phase::Connected(_) => {}
            other => {
                self.shown = None;
                self.wait(&other, cx);
            }
        }
        cx.notify();
    }

    fn open_folders(
        &self,
        server: &ServerProfile,
        files: std::sync::Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) {
        let folder = server
            .local_dir
            .clone()
            .unwrap_or_else(|| self.services.home.clone());
        let local = self.local.read(cx).model();
        local.update(cx, |column, cx| {
            column.show(Source::Local, Place::Local(folder), cx);
        });
        let remote = self.remote.read(cx).model();
        if let Some(folder) = &server.remote_dir {
            let place = Place::Remote(RemotePath::parse(folder));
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
            Phase::Connecting => Listing::Loading,
            Phase::Failed(message) => Listing::Failed(message.clone()),
            _ => Listing::Idle,
        };
        let remote = self.remote.read(cx).model();
        remote.update(cx, |column, cx| column.clear(listing, cx));
        let local = self.local.read(cx).model();
        let server = self.session.read(cx).server(cx);
        let folder = server
            .and_then(|server| server.local_dir.clone())
            .unwrap_or_else(|| self.services.home.clone());
        local.update(cx, |column, cx| {
            if column.place().is_none() {
                column.show(Source::Local, Place::Local(folder), cx);
            }
        });
    }

    /// Forgets the folders, so that the next server starts with its own.
    pub(crate) fn reset(&mut self, cx: &mut Context<Self>) {
        for column in [&self.local, &self.remote] {
            let model = column.read(cx).model();
            model.update(cx, |column, cx| column.clear(Listing::Idle, cx));
        }
        self.shown = None;
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let half = |view: &Entity<ColumnView>| div().flex_1().min_w_0().child(view.clone());
        div()
            .size_full()
            .flex()
            .gap(px(14.))
            .child(half(&self.local))
            .child(half(&self.remote))
    }
}

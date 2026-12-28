//! The comparison of the two folders on screen: opening it and doing what it asks for.

use std::{collections::HashSet, path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, IntoElement as _, SharedString, Subscription,
    Window,
};
use sluice_core::{CompareRules, RemotePath, ServerId, ServerProfile};
use sluice_remote::{Plan, RemoteError, RemoteFs};

use super::{Cover, Files, Question, side::Side};
use crate::{
    strings,
    views::compare::{CompareEvent, CompareView, Compared, Deletion},
};

/// The comparison on screen.
pub(super) struct Comparing {
    view: Entity<CompareView>,
    server: ServerId,
    _events: Subscription,
}

impl Files {
    /// Whether the comparison lies over the page.
    pub(crate) fn is_comparing(&self) -> bool {
        self.comparing.is_some()
    }

    /// The view of the comparison, which the window draws. Also gives the keyboard back to
    /// the columns once it is gone.
    pub(crate) fn comparison(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self
            .comparing
            .as_ref()
            .map(|comparing| comparing.view.clone().into_any_element());
        if view.is_none() {
            self.uncovered(Cover::Comparison, window, cx);
        }
        view
    }

    pub(super) fn start_comparison(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((local, remote)) = self.joined(cx) {
            self.compare_folders(local, remote, window, cx);
        }
    }

    /// Compares two folders that belong together, whether or not they are on screen.
    pub(crate) fn compare_folders(
        &mut self,
        local: PathBuf,
        remote: RemotePath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let rules = CompareRules::new(&server, self.catalog.read(cx).synced());
        let id = server.id.clone();
        let compared = Compared {
            local,
            remote,
            id: server.id,
            server: server.name.into(),
        };
        let transfers = self.transfers.clone();
        let view = cx.new(|cx| CompareView::new(compared, files, rules, transfers, window, cx));
        let events = cx.subscribe(&view, |this, _, event, cx| this.asked(event, cx));
        self.note = None;
        self.covered = Some(Cover::Comparison);
        self.comparing = Some(Comparing {
            view,
            server: id,
            _events: events,
        });
        cx.notify();
    }

    fn asked(&mut self, event: &CompareEvent, cx: &mut Context<Self>) {
        match event {
            CompareEvent::Close => self.comparing = None,
            CompareEvent::Reconnect => self.connect_again(cx),
            CompareEvent::Differences(versions) => cx.emit(super::FilesEvent::Differences {
                versions: versions.clone(),
                from_comparison: true,
            }),
            CompareEvent::Upload(plan) => {
                let plan = Plan::clone(plan);
                if self.asks_live(&plan, cx) {
                    self.question = Some(Question::Live {
                        plan,
                        compared: true,
                    });
                } else if plan.newer_targets().next().is_some() {
                    self.question = Some(Question::Overwrite { plan, upload: true });
                } else {
                    self.send(plan, cx);
                }
            }
            CompareEvent::Delete(deletions) => {
                self.question = Some(Question::DeleteCompared(deletions.clone()));
            }
        }
        cx.notify();
    }

    /// Queues what was compared and closes the view, so that the queue shows the progress.
    /// The view only goes once the server has answered: without it nothing can be sent, and
    /// the ticks would be lost.
    pub(super) fn send(&mut self, plan: Plan, cx: &mut Context<Self>) {
        let Some(view) = self
            .comparing
            .as_ref()
            .map(|comparing| comparing.view.clone())
        else {
            return self.start(plan, cx);
        };
        let Some((_, files)) = self.connection(cx) else {
            let reason = strings::remote_error(&RemoteError::Disconnected);
            return view.update(cx, |view, cx| view.not_sent(&reason, cx));
        };
        let listed = files.list(view.read(cx).folder().clone());
        view.update(cx, CompareView::checking);
        cx.spawn(async move |this, cx| {
            let listed = listed.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.checked(&view, listed.err(), plan, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn checked(
        &mut self,
        view: &Entity<CompareView>,
        error: Option<RemoteError>,
        plan: Plan,
        cx: &mut Context<Self>,
    ) {
        // Closed while the server was asked.
        let open = self.comparing.as_ref();
        if open.is_none_or(|comparing| comparing.view != *view) {
            return;
        }
        match error {
            // A folder that is not there yet is made by the upload.
            Some(error) if !matches!(error, RemoteError::NotFound) => {
                tracing::warn!(%error, "nothing was sent from the comparison");
                let reason = strings::remote_error(&error);
                view.update(cx, |view, cx| view.not_sent(&reason, cx));
            }
            _ => {
                self.comparing = None;
                self.start(plan, cx);
            }
        }
        cx.notify();
    }

    /// Lets a comparison that outlived its connection go on with the new one.
    pub(super) fn hand_to_comparison(
        &mut self,
        server: &ServerProfile,
        files: &Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) {
        match &self.comparing {
            Some(comparing) if comparing.server == server.id => {
                let files = Arc::clone(files);
                comparing.view.update(cx, |view, cx| view.adopt(files, cx));
            }
            _ => self.comparing = None,
        }
    }

    fn connect_again(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| {
            if let Some(id) = session.server(cx).map(|server| server.id.clone()) {
                session.connect(id, cx);
            }
        });
    }

    /// Deletes on the server what the question named, one after the other until one fails.
    pub(super) fn delete_compared(&mut self, deletions: Vec<Deletion>, cx: &mut Context<Self>) {
        let Some((_, files)) = self.connection(cx) else {
            return;
        };
        let view = self
            .comparing
            .as_ref()
            .map(|comparing| comparing.view.clone());
        if let Some(view) = &view {
            view.update(cx, CompareView::deleting);
        }
        self.changing += 1;
        let attempt = self.session.read(cx).attempt();
        let work = cx.background_executor().spawn(async move {
            let mut gone = HashSet::new();
            for one in deletions {
                if let Err(error) = files.delete(one.target.clone()).await {
                    tracing::warn!(%error, "deleting failed");
                    let reason = strings::remote_error(&error);
                    let trouble = strings::change_failed(&one.line, &reason);
                    return (gone, Some(SharedString::from(trouble)));
                }
                gone.insert(one.line);
            }
            (gone, None)
        });
        cx.spawn(async move |this, cx| {
            let (gone, trouble) = work.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.changing -= 1;
                if attempt != this.session.read(cx).attempt() {
                    return;
                }
                match &view {
                    Some(view) if this.comparing.is_some() => {
                        view.update(cx, |view, cx| view.deleted(&gone, trouble, cx));
                    }
                    // Closed meanwhile; the file view says what did not work.
                    _ => this.note = trouble,
                }
                this.refresh_soon(Side::Remote, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

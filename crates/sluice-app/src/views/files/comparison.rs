//! The comparison of the two folders on screen: opening it and doing what it asks for.

use std::{collections::HashSet, path::PathBuf};

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, IntoElement as _, SharedString, Subscription,
    Window,
};
use sluice_core::{CompareRules, RemotePath};
use sluice_remote::Plan;

use super::{Files, Question, side::Side};
use crate::{
    strings,
    views::compare::{CompareEvent, CompareView, Compared, Deletion},
};

/// The comparison on screen.
pub(super) struct Comparing {
    view: Entity<CompareView>,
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
        if view.is_none() && std::mem::take(&mut self.compared_last) {
            self.take_keyboard(window, cx);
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
        self.compared_last = true;
        self.comparing = Some(Comparing {
            view,
            _events: events,
        });
        cx.notify();
    }

    fn asked(&mut self, event: &CompareEvent, cx: &mut Context<Self>) {
        match event {
            CompareEvent::Close => self.comparing = None,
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
    pub(super) fn send(&mut self, plan: Plan, cx: &mut Context<Self>) {
        self.comparing = None;
        self.start(plan, cx);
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

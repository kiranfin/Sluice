//! Changing the rights of what is picked on the server, and saying how it went.

use std::sync::Arc;

use gpui_kit::{AppContext as _, Context, Entity, SharedString, Subscription, Window};
use sluice_remote::{ModeJob, ModeReport, ModeRun, RemoteError};

use super::{
    Files, Question,
    dialogs::NAMED,
    permissions::{PermissionsEvent, PermissionsView},
    side::Side,
};
use crate::{model::Place, strings};

/// The dialog on screen.
pub(super) struct Permissions {
    pub(super) view: Entity<PermissionsView>,
    run: Option<Arc<ModeRun>>,
    _events: Subscription,
}

impl Files {
    /// Whether something picked on the server can have its rights changed.
    pub(super) fn has_rights_to_change(&self, cx: &gpui_kit::App) -> bool {
        self.selection(cx).is_some_and(|(side, _, entries)| {
            side == Side::Remote && entries.iter().any(|entry| !entry.link)
        })
    }

    pub(super) fn ask_permissions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, Place::Remote(folder), entries)) = self.selection(cx) else {
            return;
        };
        let focus = self.dialog_focus.clone();
        let view = cx.new(|cx| PermissionsView::new(folder, entries.to_vec(), focus, window, cx));
        let events = cx.subscribe(&view, |this, _, event, cx| match event {
            PermissionsEvent::Apply(job, run) => this.change_rights(job.clone(), run.clone(), cx),
            PermissionsEvent::Close => {
                this.permissions = None;
                cx.notify();
            }
        });
        self.permissions = Some(Permissions {
            view,
            run: None,
            _events: events,
        });
        cx.notify();
    }

    /// Closes the dialog and stops what it runs.
    pub(super) fn drop_permissions(&mut self) {
        if let Some(run) = self.permissions.take().and_then(|open| open.run) {
            run.cancel();
        }
    }

    fn change_rights(&mut self, job: ModeJob, run: Arc<ModeRun>, cx: &mut Context<Self>) {
        let Some((_, files)) = self.connection(cx) else {
            return;
        };
        if let Some(open) = &mut self.permissions {
            open.run = Some(run.clone());
        }
        self.busy = Some(strings::CHANGING_RIGHTS.get());
        self.note = None;
        self.changing += 1;
        let attempt = self.session.read(cx).attempt();
        let work = cx
            .background_executor()
            .spawn(files.set_permissions(job, run));
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.changing -= 1;
                if attempt == this.session.read(cx).attempt() {
                    this.rights_done(result, cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn rights_done(&mut self, result: Result<ModeReport, RemoteError>, cx: &mut Context<Self>) {
        self.busy = None;
        self.permissions = None;
        match result {
            Ok(report) if report.missed.is_empty() => {
                self.say(strings::rights_changed(&report), None, cx);
            }
            Ok(report) => self.tell_missed(&report),
            Err(RemoteError::ChmodUnsupported) => self.tell(Question::Notice {
                title: strings::NO_CHMOD_TITLE.into(),
                body: strings::NO_CHMOD_BODY.into(),
                names: Vec::new(),
            }),
            Err(error) => {
                tracing::warn!(%error, "changing the rights failed");
                let reason = strings::remote_error(&error);
                self.note = Some(strings::rights_failed(&reason).into());
            }
        }
        self.column(Side::Remote, cx)
            .update(cx, crate::model::Column::refresh);
        cx.notify();
    }

    fn tell_missed(&mut self, report: &ModeReport) {
        let missed = &report.missed;
        let named = missed.iter().take(NAMED);
        let named = named.map(|one| strings::missed_line(one, missed));
        let more = missed.len().saturating_sub(NAMED);
        let rest = (more > 0).then(|| strings::and_more(more));
        self.tell(Question::Notice {
            title: strings::MISSED_TITLE.into(),
            body: strings::missed_body(report).into(),
            names: named.chain(rest).map(SharedString::from).collect(),
        });
    }

    /// Puts a message where the dialog was, and the keyboard into it.
    fn tell(&mut self, notice: Question) {
        self.question = Some(notice);
        self.refocus = true;
    }
}

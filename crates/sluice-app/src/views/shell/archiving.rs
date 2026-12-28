//! The jobs that pack and unpack on the servers: the strip above the lists of their server,
//! and which tab is told how they went.

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, Window};
use sluice_core::ServerId;

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, job_strip},
    model::{ArchiveEnded, Archives},
    strings,
};

impl Shell {
    /// The jobs of all servers, which the window draws and listens to.
    pub(super) fn follow_archives(window: &mut Window, cx: &mut Context<Self>) -> Entity<Archives> {
        let archives = cx.new(|_| Archives::default());
        cx.observe(&archives, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&archives, window, |this, _, ended, window, cx| {
            this.archive_ended(ended, window, cx);
        })
        .detach();
        archives
    }

    /// Tells the tab in front if it is for that server, else another one that is, so that
    /// the end of a job is never lost.
    fn archive_ended(&mut self, ended: &ArchiveEnded, window: &mut Window, cx: &mut Context<Self>) {
        let server = &ended.task.server;
        let index = if self.chosen_in_front(server, cx) {
            self.tabs.front
        } else {
            self.tab_of(server, cx).unwrap_or(self.tabs.front)
        };
        let files = self.tabs.list[index].files.clone();
        files.update(cx, |files, cx| files.archive_ended(ended, window, cx));
    }

    fn tab_of(&self, server: &ServerId, cx: &Context<Self>) -> Option<usize> {
        let mut tabs = self.tabs.list.iter();
        tabs.position(|tab| tab.session.read(cx).chosen() == Some(server))
    }

    /// What runs for the server of the front tab.
    pub(super) fn archive_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let server = self.tabs.front().session.read(cx).chosen()?.clone();
        let run = self.archives.read(cx).of(&server)?;
        let what = run.task.what();
        let (done, total, stopping) = (run.done, run.total, run.stopping());
        let percent = u16::try_from(done.saturating_mul(100) / total.max(1));
        let share = f32::from(percent.unwrap_or(100)) / 100.;
        let count = (total > 0).then(|| strings::done_of(done, total).into());
        let stop = ActionButton::new("job-cancel", strings::CANCEL, ButtonKind::Secondary)
            .small()
            .enabled(!stopping)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.archives
                    .update(cx, |archives, cx| archives.stop(&server, cx));
            }));
        Some(job_strip(what, share, count, stop, cx))
    }
}

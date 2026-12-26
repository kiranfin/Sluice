//! The message of Windows once a long queue or command has ended, or the queue only waits
//! for a login, while Sluice was not in front.

use std::time::Duration;

use gpui_kit::{Context, Entity, SystemNotification, Window};

use super::Shell;
use crate::{
    model::{Ended, Finished, Runs, Transfers},
    strings,
};

/// A queue or command shorter than this is over before anyone has turned to something else.
const LONG: Duration = Duration::from_secs(10);
/// A newer message replaces the one before of its kind.
const TAG: &str = "transfers";
const COMMAND_TAG: &str = "command";

impl Shell {
    /// Tells about long queues, and brings the window forward when the message is clicked.
    pub(super) fn follow_queue_end(
        transfers: &Entity<Transfers>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe(transfers, |this, _, ended: &Ended, cx| this.tell(ended, cx))
            .detach();
        let main = window.window_handle();
        cx.on_system_notification_response(move |_, cx| {
            // The window may be closing, then there is nothing to show.
            main.update(cx, |_, window, _| window.activate_window())
                .ok();
        });
    }

    /// Tells about long commands. A click on the message is handled like that of a queue.
    pub(super) fn follow_run_end(runs: &Entity<Runs>, cx: &mut Context<Self>) {
        cx.subscribe(runs, |this, _, finished: &Finished, cx| {
            this.tell_run(finished, cx);
        })
        .detach();
    }

    /// Whether something that took this long is worth a message now.
    fn worth_telling(&self, took: Duration, cx: &Context<Self>) -> bool {
        let wanted = !self.catalog.read(cx).settings().no_queue_message;
        // Terminals in windows of their own count as Sluice being in front, too.
        wanted && cx.active_window().is_none() && took >= LONG
    }

    fn tell_run(&self, finished: &Finished, cx: &Context<Self>) {
        let server = self.catalog.read(cx).server(&finished.server);
        let Some(server) = server.filter(|_| self.worth_telling(finished.took, cx)) else {
            return;
        };
        cx.show_system_notification(SystemNotification {
            tag: COMMAND_TAG.into(),
            title: strings::run_ended_title(&finished.name, finished.good).into(),
            body: server.name.clone().into(),
            actions: Vec::new(),
        });
    }

    fn tell(&self, ended: &Ended, cx: &Context<Self>) {
        let nothing = (ended.arrived, ended.failed, ended.waiting, ended.logins) == (0, 0, 0, 0);
        if !self.worth_telling(ended.took, cx) || nothing {
            return;
        }
        let waiting = ended.waiting + ended.logins;
        cx.show_system_notification(SystemNotification {
            tag: TAG.into(),
            title: strings::queue_ended_title(ended.failed, waiting).into(),
            body: strings::queue_ended_body(ended).into(),
            actions: Vec::new(),
        });
    }
}

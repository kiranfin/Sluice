//! The message of Windows once a long queue has ended, or only waits for a login, while
//! Sluice was not in front.

use std::time::Duration;

use gpui_kit::{Context, Entity, SystemNotification, Window};

use super::Shell;
use crate::{
    model::{Ended, Transfers},
    strings,
};

/// A queue shorter than this is over before anyone has turned to something else.
const LONG: Duration = Duration::from_secs(10);
/// A newer message replaces the one before.
const TAG: &str = "transfers";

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

    fn tell(&self, ended: &Ended, cx: &Context<Self>) {
        let wanted = !self.catalog.read(cx).settings().no_queue_message;
        let nothing = (ended.arrived, ended.failed, ended.waiting, ended.logins) == (0, 0, 0, 0);
        // Terminals in windows of their own count as Sluice being in front, too.
        let away = cx.active_window().is_none();
        if !wanted || !away || ended.took < LONG || nothing {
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

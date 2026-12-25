//! The short word about what just happened, which leaves again after a while.

use std::time::Duration;

use gpui_kit::{AnyElement, Context, SharedString, Task};

use super::Files;
use crate::components::toast;

/// How long it stays.
const STAY: Duration = Duration::from_secs(5);

/// What is on screen at the moment.
pub(super) struct Said {
    text: SharedString,
    code: Option<SharedString>,
    /// Takes it away again; a newer word replaces the old one and its timer.
    _leave: Task<()>,
}

impl Files {
    pub(crate) fn say(
        &mut self,
        text: impl Into<SharedString>,
        code: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let leave = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(STAY).await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.said = None;
                cx.notify();
            })
            .ok();
        });
        self.said = Some(Said {
            text: text.into(),
            code,
            _leave: leave,
        });
        cx.notify();
    }

    pub(super) fn toast(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let said = self.said.as_ref()?;
        Some(toast("said", said.text.clone(), said.code.clone(), cx))
    }
}

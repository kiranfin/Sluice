//! The short word about what just happened, which leaves again after a while.

use std::time::Duration;

use gpui_kit::{AnyElement, Context, IntoElement as _, SharedString, Task};

use super::{
    Files,
    moving::{Move, Purpose},
    side::Side,
};
use crate::{
    components::{ActionButton, ButtonKind, toast},
    strings,
};

/// How long it stays.
const STAY: Duration = Duration::from_secs(5);
/// How long it stays while there is something to take back.
const STAY_UNDOABLE: Duration = Duration::from_secs(10);

/// What is on screen at the moment.
pub(super) struct Said {
    text: SharedString,
    code: Option<SharedString>,
    /// The move that takes back what it says.
    back: Option<Move>,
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
        self.keep_said(text.into(), (code, None), cx);
    }

    /// Says what was moved and offers to move it back.
    pub(super) fn say_undoable(&mut self, text: String, back: Move, cx: &mut Context<Self>) {
        self.keep_said(text.into(), (None, Some(back)), cx);
    }

    fn keep_said(
        &mut self,
        text: SharedString,
        (code, back): (Option<SharedString>, Option<Move>),
        cx: &mut Context<Self>,
    ) {
        let stay = if back.is_some() { STAY_UNDOABLE } else { STAY };
        let leave = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stay).await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.said = None;
                cx.notify();
            })
            .ok();
        });
        self.said = Some(Said {
            text,
            code,
            back,
            _leave: leave,
        });
        cx.notify();
    }

    /// The paths of a server move mean nothing without its connection.
    pub(super) fn forget_server_undo(&mut self) {
        let back = self.said.as_ref().and_then(|said| said.back.as_ref());
        if back.is_some_and(|back| Side::of(&back.from) == Side::Remote) {
            self.said = None;
        }
    }

    fn undo_move(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            self.note = Some(strings::STILL_BUSY.into());
            cx.notify();
        } else if let Some(back) = self.said.take().and_then(|said| said.back) {
            self.start_move(back, Purpose::Undo, cx);
        }
    }

    pub(super) fn toast(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let said = self.said.as_ref()?;
        let undo = said.back.as_ref().map(|_| {
            ActionButton::new("said-undo", strings::UNDO_MOVE, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|this, _, _, cx| this.undo_move(cx)))
                .into_any_element()
        });
        let extra = (said.code.clone(), undo);
        Some(toast("said", said.text.clone(), extra, cx))
    }
}

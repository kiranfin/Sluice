//! What the view shows instead of a list: under way, nothing to do and failed.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::{CompareEvent, CompareView, Stage};
use crate::{
    components::{ActionButton, ButtonKind, icon, state_screen},
    strings, theme,
};

impl CompareView {
    pub(super) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.stage {
            Stage::Running(scan) => Self::running(scan.seen(), cx),
            Stage::Failed(reason) => self.failed(reason.clone(), cx),
            Stage::Done(done) if done.review.is_empty() => Self::equal(done, cx),
            Stage::Done(done) => self.results(done, cx),
        }
    }

    pub(super) fn close_button(
        id: &'static str,
        kind: ButtonKind,
        cx: &Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, strings::CLOSE, kind)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
    }

    fn running((folders, files): (usize, usize), cx: &Context<Self>) -> AnyElement {
        let seen = if folders + files == 0 {
            strings::PREPARING.into()
        } else {
            strings::compare_seen(files, folders)
        };
        let cancel = ActionButton::new("compare-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        state_screen(
            "compare-running",
            None,
            strings::COMPARE_RUNNING,
            [seen.into()],
            vec![cancel],
            cx,
        )
    }

    fn failed(&self, reason: SharedString, cx: &Context<Self>) -> AnyElement {
        // A login that only the user can make: another try would get the same answer.
        let lost = self.files.login_is_lost();
        let bad = theme::current(cx).colors.bad;
        let label = if lost {
            strings::RECONNECT
        } else {
            strings::RETRY
        };
        let retry = ActionButton::new("compare-retry", label, ButtonKind::Primary).on_click(
            cx.listener(move |this, _, window, cx| {
                if lost {
                    cx.emit(CompareEvent::Reconnect);
                } else {
                    this.start(window, cx);
                }
            }),
        );
        let close = Self::close_button("compare-close", ButtonKind::Secondary, cx);
        state_screen(
            "compare-failed",
            Some(icon("warn", bad).size(px(28.)).into_any_element()),
            strings::COMPARE_FAILED,
            [reason],
            vec![retry, close],
            cx,
        )
    }

    fn equal(done: &super::Done, cx: &Context<Self>) -> AnyElement {
        let good = theme::current(cx).colors.ok;
        let (folders, files) = done.seen;
        let close = Self::close_button("compare-close", ButtonKind::Primary, cx);
        let calm = state_screen(
            "compare-equal",
            Some(icon("check", good).size(px(28.)).into_any_element()),
            strings::COMPARE_EQUAL,
            [strings::compare_equal(files, folders).into()],
            vec![close],
            cx,
        );
        // What was left out was not compared, so it is said here, too.
        div()
            .flex_1()
            .flex()
            .flex_col()
            .children(Self::left_out(done, cx))
            .child(calm)
            .into_any_element()
    }
}

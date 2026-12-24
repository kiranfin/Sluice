//! What the view shows instead of a list: under way, nothing to do and failed.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{CompareView, Stage};
use crate::{
    components::{ActionButton, ButtonKind, icon},
    strings, theme,
};

/// A centered heading with an explanation and the ways out.
fn state(
    id: &'static str,
    picture: Option<AnyElement>,
    heading: &'static str,
    detail: impl Into<SharedString>,
    buttons: Vec<ActionButton>,
    cx: &Context<CompareView>,
) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .id(id)
        .test_support()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .p(px(20.))
        .text_center()
        .text_color(muted)
        .children(picture)
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::current(cx).colors.text)
                .child(heading),
        )
        .child(div().max_w(px(440.)).child(detail.into()))
        .child(div().flex().gap(px(8.)).mt(px(4.)).children(buttons))
        .into_any_element()
}

impl CompareView {
    pub(super) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.stage {
            Stage::Running(scan) => Self::running(scan.seen(), cx),
            Stage::Failed(reason) => Self::failed(reason.clone(), cx),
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
            strings::PREPARING.to_owned()
        } else {
            strings::compare_seen(files, folders)
        };
        let cancel = ActionButton::new("compare-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        state(
            "compare-running",
            None,
            strings::COMPARE_RUNNING,
            seen,
            vec![cancel],
            cx,
        )
    }

    fn failed(reason: SharedString, cx: &Context<Self>) -> AnyElement {
        let bad = theme::current(cx).colors.bad;
        let retry = ActionButton::new("compare-retry", strings::RETRY, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)));
        let close = Self::close_button("compare-close", ButtonKind::Secondary, cx);
        state(
            "compare-failed",
            Some(icon("warn", bad).size(px(28.)).into_any_element()),
            strings::COMPARE_FAILED,
            reason,
            vec![retry, close],
            cx,
        )
    }

    fn equal(done: &super::Done, cx: &Context<Self>) -> AnyElement {
        let good = theme::current(cx).colors.ok;
        let (folders, files) = done.seen;
        let close = Self::close_button("compare-close", ButtonKind::Primary, cx);
        let calm = state(
            "compare-equal",
            Some(icon("check", good).size(px(28.)).into_any_element()),
            strings::COMPARE_EQUAL,
            strings::compare_equal(files, folders),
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

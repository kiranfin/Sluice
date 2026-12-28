//! The signs of a live server: a red edge beside what names it, and a chip that says so.

use gpui_kit::{
    App, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::icon::hint;
use crate::{strings, theme};

/// The edge at the left of the tab or the list entry of a live server, `inset` from its side.
pub(super) fn live_edge(inset: f32, cx: &App) -> Div {
    div()
        .absolute()
        .left(px(inset))
        .top(px(7.))
        .bottom(px(7.))
        .w(px(3.))
        .rounded_r(px(3.))
        .bg(theme::current(cx).colors.bad)
}

/// The word "Live" in red, for the status bar and the header of a question.
pub fn live_chip(id: &'static str, cx: &App) -> impl IntoElement + use<> {
    let bad = theme::current(cx).colors.bad;
    div()
        .id(id)
        .aria_label(strings::LIVE_SERVER)
        .flex_shrink_0()
        .flex()
        .items_center()
        .h(px(18.))
        .px(px(7.))
        .rounded(px(9.))
        .bg(Rgba { a: 0.18, ..bad })
        .text_color(bad)
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .tooltip(hint(strings::LIVE_CHIP_TIP.into()))
        .child(strings::LIVE_CHIP)
        .test_support()
}

//! A message across the page that stays until it is closed or no longer true.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::icon::icon;
use crate::theme;

/// `text` as an error with an optional button at its end.
pub fn strip(text: impl Into<SharedString>, action: Option<AnyElement>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .min_h(px(36.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(5.))
        .pl(px(14.))
        .pr(px(6.))
        .rounded(px(11.))
        .bg(c.panel)
        .text_color(c.bad)
        .child(div().flex_1().min_w_0().child(text.into()))
        .children(action)
        .into_any_element()
}

/// `text` as something to know, not as an error, with what can be done about it.
pub fn warning_strip(
    text: impl Into<SharedString>,
    action: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .min_h(px(36.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .mx(px(6.))
        .py(px(5.))
        .px(px(14.))
        .rounded(px(10.))
        .bg(c.control)
        .child(icon("warn", c.status_changed))
        .child(div().flex_1().min_w_0().child(text.into()))
        .children(action)
        .into_any_element()
}

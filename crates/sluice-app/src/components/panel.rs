//! A card with a heading, filled by one file list.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, div, px,
};

use crate::theme;

/// `title` with an optional `action` beside it, `below` it and `body` in the remaining
/// space.
pub fn panel(
    id: &'static str,
    title: impl Into<SharedString>,
    action: Option<AnyElement>,
    below: impl IntoElement,
    body: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let heading = div()
        .flex()
        .justify_between()
        .items_center()
        .gap(px(10.))
        .h(px(28.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.into()),
        )
        .children(action);
    div()
        .id(id)
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(20.))
        .bg(c.panel)
        .child(
            div()
                .px(px(20.))
                .pt(px(14.))
                .pb(px(10.))
                .child(heading)
                .child(below),
        )
        .child(div().flex_1().min_h_0().px(px(10.)).child(body))
        .into_any_element()
}

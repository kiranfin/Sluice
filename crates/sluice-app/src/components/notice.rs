//! What fills a list when there is nothing to list: loading, empty or an error.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, SharedString, Styled as _, div, px,
};

use crate::theme;

/// A centered message with an optional way out. `bad` colors it as an error.
pub fn notice(
    message: impl Into<SharedString>,
    bad: bool,
    action: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.))
        .px(px(24.))
        .pb(px(60.))
        .text_center()
        .child(
            div()
                .text_color(if bad { c.bad } else { c.muted })
                .child(message.into()),
        )
        .children(action)
        .into_any_element()
}

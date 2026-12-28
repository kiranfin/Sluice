//! The bar that says how far something has come.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, Styled as _, div, px, relative,
};

use crate::theme;

/// How far something has come, `share` from 0 to 1.
pub fn progress_bar(share: f32, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let done = div()
        .h_full()
        .rounded(px(2.))
        .w(relative(share.clamp(0., 1.)))
        .bg(c.accent);
    div()
        .w(px(240.))
        .h(px(4.))
        .rounded(px(2.))
        .bg(c.control_hover)
        .child(done)
        .into_any_element()
}

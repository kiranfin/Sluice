//! The signs that something is done with `sudo`, so that it is always clear who writes.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Rgba, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::icon::{hint, icon};
use crate::{strings, theme};

/// The chip below a file that is read and written as root.
pub fn root_mark(id: &'static str, cx: &App) -> AnyElement {
    let changed = theme::current(cx).colors.status_changed;
    div()
        .id(id)
        .aria_label(strings::WITH_ROOT_TIP)
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(5.))
        .h(px(22.))
        .px(px(9.))
        .rounded(px(11.))
        .bg(Rgba { a: 0.18, ..changed })
        .text_color(changed)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .tooltip(hint(strings::WITH_ROOT_TIP.into()))
        .child(icon("lock", changed))
        .child(strings::WITH_ROOT)
        .test_support()
        .into_any_element()
}

/// In the status bar: the password for `sudo` is kept.
pub fn root_known(id: &'static str, cx: &App) -> AnyElement {
    let changed = theme::current(cx).colors.status_changed;
    div()
        .id(id)
        .aria_label(strings::ROOT_KNOWN)
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_color(changed)
        .child(icon("lock", changed).size(px(14.)))
        .child(strings::ROOT_KNOWN)
        .test_support()
        .into_any_element()
}

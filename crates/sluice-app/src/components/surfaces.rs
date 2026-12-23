//! Small containers with a look of their own.

use gpui_kit::{
    AnyElement, App, BoxShadow, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, div, point, px,
};

use crate::theme;

/// The raised surface of dialogs and of what is dragged.
pub fn floating(cx: &App) -> Div {
    let c = &theme::current(cx).colors;
    div()
        .bg(c.panel)
        .border_1()
        .border_color(c.line)
        .rounded(px(14.))
        .shadow(vec![BoxShadow {
            color: c.shadow.into(),
            offset: point(px(0.), px(14.)),
            blur_radius: px(40.),
            spread_radius: px(0.),
            inset: false,
        }])
        .occlude()
}

/// A host key fingerprint, set apart so that it can be compared letter by letter.
pub fn fingerprint_box(fingerprint: impl Into<SharedString>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(9.))
        .bg(c.bg)
        .font_family("Geist Mono")
        .child(fingerprint.into())
        .into_any_element()
}

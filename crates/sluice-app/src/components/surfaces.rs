//! Small containers with a look of their own.

use gpui_kit::{
    AnyElement, App, BoxShadow, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, div, point, px,
};

use super::code_editor::without_ligatures;
use crate::theme;

/// The letters of a terminal, for paths, commands and what programs write.
pub(super) const MONO: &str = "Geist Mono";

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

/// Text that has to be read letter by letter, such as a fingerprint or lines about to be
/// pasted into a shell, set apart in fixed pitch.
pub fn mono_box(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(9.))
        .bg(c.bg)
        .font_family(MONO)
        .child(text.into())
        .into_any_element()
}

/// Quiet letters in fixed pitch, each drawn on its own, such as `rw-r--r--`.
pub fn fixed_letters(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .font_family(MONO)
        .font_features(without_ligatures())
        .text_color(theme::current(cx).colors.muted)
        .child(text.into())
        .into_any_element()
}

/// Words that are not Sluice's own, set apart below a line that says whose they are.
pub fn quoted(
    caption: impl Into<SharedString>,
    words: impl Into<SharedString>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let caption = div()
        .text_size(px(12.))
        .text_color(c.muted)
        .child(caption.into());
    div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(9.))
        .bg(c.bg)
        .child(caption)
        .child(div().text_color(c.text).child(words.into()))
        .into_any_element()
}

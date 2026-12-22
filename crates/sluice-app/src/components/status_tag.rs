//! The pill that tells how a file differs.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement as _, ParentElement as _, Styled as _, div, px,
};

use crate::{strings, theme};

/// What is special about a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Only exists on this PC.
    New,
    /// Differs from the server copy.
    Changed,
    /// Open in the editor.
    Open,
}

/// A small colored label.
pub fn status_tag(status: Status, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (label, fill, ink) = match status {
        Status::New => (strings::STATUS_NEW, c.tag_new, c.tag_new_ink),
        Status::Changed => (strings::STATUS_CHANGED, c.tag_changed, c.tag_changed_ink),
        Status::Open => (strings::STATUS_OPEN, c.kind_config, c.kind_config_ink),
    };
    div()
        .flex_shrink_0()
        .px(px(9.))
        .py(px(3.))
        .rounded(px(20.))
        .bg(fill)
        .text_color(ink)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .child(label)
        .into_any_element()
}

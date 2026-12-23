//! A question that deserves a closer look: an icon beside a heading and what explains it.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    div, px,
};

use super::icon::icon;
use crate::theme;

/// What the icon says about the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// Something to decide.
    Question,
    /// Something may be wrong.
    Warning,
}

/// `heading` and `blocks` below it, with the icon of `kind` on the left.
pub fn message(
    kind: MessageKind,
    heading: impl Into<SharedString>,
    blocks: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (name, color) = match kind {
        MessageKind::Question => ("ask", c.status_new),
        MessageKind::Warning => ("warn", c.status_changed),
    };
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading.into()),
        )
        .children(blocks);
    div()
        .flex()
        .flex_shrink_0()
        .gap(px(14.))
        .child(icon(name, color).size(px(28.)))
        .child(text)
        .into_any_element()
}

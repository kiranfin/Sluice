//! A question that deserves a closer look: an icon beside a heading and what explains it.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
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

/// A line above a question that says where on the way to a server it stands.
pub fn way_note(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let text = text.into();
    div()
        .id("way-note")
        .test_support()
        .role(Role::Label)
        .aria_label(text.clone())
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .text_size(px(12.))
        .text_color(muted)
        .child(icon("server", muted))
        .child(text)
        .into_any_element()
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
    let heading: SharedString = heading.into();
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .id("message-heading")
                .test_support()
                .role(Role::Heading)
                .aria_label(heading.clone())
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading),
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

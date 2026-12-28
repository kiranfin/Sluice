//! The card of one file list.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, div, px,
};

use super::{icon::icon, said::said};
use crate::theme;

/// The first line of a panel.
pub struct PanelHeading {
    /// Bundled icon.
    pub icon: &'static str,
    /// Whose files these are.
    pub title: SharedString,
    /// Whether menus and keys apply to this panel. The other one is quieter.
    pub active: bool,
    /// What follows the title, such as the path.
    pub tools: Vec<AnyElement>,
}

/// `heading`, `body` in the remaining space and `foot` as a quiet last line.
pub fn panel(
    id: &'static str,
    heading: PanelHeading,
    body: impl IntoElement,
    foot: impl Into<SharedString>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (icon_color, title_color) = if heading.active {
        (c.accent, c.text)
    } else {
        (c.muted, c.muted)
    };
    let title = div()
        .max_w(px(150.))
        .mr(px(4.))
        .flex_shrink_0()
        .truncate()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(title_color)
        .child(heading.title);
    let heading = div()
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(14.))
        .pr(px(9.))
        .child(icon(heading.icon, icon_color))
        .child(title)
        .children(heading.tools);
    let foot = div()
        .h(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .px(px(14.))
        .text_size(px(12.))
        .text_color(c.muted)
        .child(said(foot));
    div()
        .id(id)
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(11.))
        .bg(c.panel)
        .child(heading)
        .child(div().flex_1().min_h_0().px(px(6.)).child(body))
        .child(foot)
        .into_any_element()
}

//! What a view shows instead of its content: under way, nothing to show and failed.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::ActionButton;
use crate::theme;

/// A centered heading with explanations and the ways out.
pub fn state_screen(
    id: &'static str,
    picture: Option<AnyElement>,
    heading: impl Into<SharedString>,
    details: impl IntoIterator<Item = SharedString>,
    buttons: Vec<ActionButton>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let detail = |text| div().max_w(px(440.)).child(text);
    div()
        .id(id)
        .test_support()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .p(px(20.))
        .text_center()
        .text_color(c.muted)
        .children(picture)
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.text)
                .child(heading.into()),
        )
        .children(details.into_iter().map(detail))
        .child(div().flex().gap(px(8.)).mt(px(4.)).children(buttons))
        .into_any_element()
}

//! The top line of the window, which replaces the Windows title bar.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    StatefulInteractiveElement as _, Styled as _, WindowControlArea, div, px,
};

use super::icon::icon;
use crate::{strings, theme};

/// Height of the line.
const HEIGHT: f32 = 40.;
/// So much room to move the window stays, however many tabs there are.
const DRAG_WIDTH: f32 = 36.;

/// The logo, `menus`, the `tabs` with the button that adds one, free space that moves the
/// window, and the window buttons.
pub fn title_bar(
    menus: Vec<AnyElement>,
    tabs: AnyElement,
    add: AnyElement,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let plain = (c.control, c.text);
    let controls = [
        control(
            WindowControlArea::Min,
            "minimize",
            strings::MINIMIZE,
            plain,
            c.muted,
        ),
        control(
            WindowControlArea::Max,
            "maximize",
            strings::MAXIMIZE,
            plain,
            c.muted,
        ),
        control(
            WindowControlArea::Close,
            "close",
            strings::CLOSE,
            (c.danger, c.danger_ink),
            c.muted,
        ),
    ];
    let divider = div()
        .w(px(1.))
        .h(px(18.))
        .mx(px(6.))
        .flex_shrink_0()
        .bg(c.line);
    div()
        .h(px(HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(
            div()
                .flex_shrink_0()
                .pl(px(14.))
                .pr(px(8.))
                .child(logo(c.primary, c.primary_ink)),
        )
        .children(menus)
        .child(divider)
        .child(tabs)
        .child(div().flex_shrink_0().pl(px(2.)).child(add))
        .child(
            div()
                .h_full()
                .flex_1()
                .min_w(px(DRAG_WIDTH))
                .window_control_area(WindowControlArea::Drag),
        )
        .children(controls)
        .into_any_element()
}

fn logo(fill: Rgba, ink: Rgba) -> impl IntoElement {
    div()
        .size(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(fill)
        .child(icon("logo", ink).size(px(13.)))
}

/// Windows itself reacts to a click on a control area, so no handler is needed.
fn control(
    area: WindowControlArea,
    name: &'static str,
    label: &'static str,
    (hover, hover_ink): (Rgba, Rgba),
    ink: Rgba,
) -> impl IntoElement {
    div()
        .id(name)
        .group(name)
        .aria_label(label)
        .w(px(46.))
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |style| style.bg(hover))
        .window_control_area(area)
        .child(
            icon(name, ink)
                .size(px(14.))
                .group_hover(name, move |style| style.text_color(hover_ink)),
        )
}

//! The top line of a window, which replaces the Windows title bar.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled as _, WindowControlArea, div, px,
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
        .child(drag_area())
        .children(window_buttons(cx))
        .into_any_element()
}

/// The top line of a window beside the main one: its name, `action` and the window buttons.
pub fn window_bar(name: impl Into<SharedString>, action: AnyElement, cx: &App) -> AnyElement {
    div()
        .h(px(HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(
            div()
                .min_w_0()
                .truncate()
                .px(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .window_control_area(WindowControlArea::Drag)
                .child(name.into()),
        )
        .child(drag_area())
        .child(div().flex_shrink_0().pr(px(8.)).child(action))
        .children(window_buttons(cx))
        .into_any_element()
}

/// Free space that moves the window.
fn drag_area() -> impl IntoElement {
    div()
        .h_full()
        .flex_1()
        .min_w(px(DRAG_WIDTH))
        .window_control_area(WindowControlArea::Drag)
}

fn window_buttons(cx: &App) -> [AnyElement; 3] {
    let c = &theme::current(cx).colors;
    let plain = (c.control, c.text);
    let close = (c.danger, c.danger_ink);
    [
        (WindowControlArea::Min, "minimize", strings::MINIMIZE, plain),
        (WindowControlArea::Max, "maximize", strings::MAXIMIZE, plain),
        (WindowControlArea::Close, "close", strings::CLOSE, close),
    ]
    .map(|(area, name, label, hover)| control(area, name, label, hover, c.muted).into_any_element())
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

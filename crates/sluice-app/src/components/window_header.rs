//! The top line of the window, which replaces the Windows title bar.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    StatefulInteractiveElement as _, Styled as _, WindowControlArea, div, px, svg,
};

use crate::{strings, theme};

/// `title` on the left, then free space that moves the window, `actions` and the window buttons.
pub fn window_header(title: impl IntoElement, actions: Vec<AnyElement>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let controls = [
        (
            WindowControlArea::Min,
            "minimize",
            strings::MINIMIZE,
            c.raised,
            c.muted,
        ),
        (
            WindowControlArea::Max,
            "maximize",
            strings::MAXIMIZE,
            c.raised,
            c.muted,
        ),
        (
            WindowControlArea::Close,
            "close",
            strings::CLOSE,
            c.bad,
            c.muted,
        ),
    ]
    .map(|(area, name, label, hover, ink)| control(area, name, label, hover, ink));

    div()
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .h_full()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .window_control_area(WindowControlArea::Drag)
                .child(title),
        )
        .children(actions)
        .child(div().flex().pl(px(6.)).children(controls))
        .into_any_element()
}

/// Windows itself reacts to a click on a control area, so no handler is needed.
fn control(
    area: WindowControlArea,
    name: &'static str,
    label: &'static str,
    hover: Rgba,
    ink: Rgba,
) -> impl IntoElement {
    div()
        .id(name)
        .aria_label(label)
        .w(px(40.))
        .h(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .hover(move |style| style.bg(hover))
        .window_control_area(area)
        .child(
            svg()
                .path(format!("icons/{name}.svg"))
                .size(px(16.))
                .text_color(ink),
        )
}

//! The top line of the window, which replaces the Windows title bar.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Rgba, SharedString,
    StatefulInteractiveElement as _, Styled as _, WindowControlArea, div, px, relative,
};

use super::icon::icon;
use crate::{strings, theme};

/// Height of the line.
const HEIGHT: f32 = 40.;

/// The logo, `menus`, free space that moves the window with `title` in the middle, and the
/// window buttons.
pub fn title_bar(menus: Vec<AnyElement>, title: impl Into<SharedString>, cx: &App) -> AnyElement {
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
    // Centered in the window and not in the free space, so that it stands still.
    let title = div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(c.muted)
        .child(div().max_w(relative(0.3)).truncate().child(title.into()));
    div()
        .relative()
        .h(px(HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(title)
        .child(
            div()
                .pl(px(14.))
                .pr(px(8.))
                .child(logo(c.primary, c.primary_ink)),
        )
        .children(menus)
        .child(
            div()
                .h_full()
                .flex_1()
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

//! The first cell of a row of a file list: its icon and its name, or the field for one.

use std::ops::Range;

use gpui_kit::{
    App, Div, Entity, HighlightStyle, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Rgba, SharedString, Styled as _, StyledText, Window,
    base::TestSupportExt as _,
    component::{Sizable as _, input::Input},
    div, px,
};
use sluice_core::FileKind;

use super::{
    FieldState,
    column_header::{CELL_PADDING, NAME_MIN},
    file_icon,
    text_menu::field_menu,
};
use crate::theme;

/// How strong the color behind what a filter found is.
const MARK_ALPHA: f32 = 0.34;

/// What Escape does while a name is typed.
pub(super) type CancelHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// `name` with a color behind the parts a filter found.
pub(super) fn marked_name(name: SharedString, marked: Vec<Range<usize>>, cx: &App) -> StyledText {
    let color = theme::current(cx).colors.status_changed;
    let mark = HighlightStyle {
        background_color: Some(
            Rgba {
                a: MARK_ALPHA,
                ..color
            }
            .into(),
        ),
        ..HighlightStyle::default()
    };
    StyledText::new(name).with_highlights(marked.into_iter().map(|range| (range, mark)))
}

/// The first cell with the icon, which the name or its field follows.
pub(super) fn name_cell(kind: FileKind, cx: &App) -> Div {
    let text = theme::current(cx).colors.text;
    div()
        .flex_1()
        .min_w(px(NAME_MIN))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(CELL_PADDING - 1.))
        .text_color(text)
        .child(file_icon(kind, cx))
}

/// The field for a name. It keeps clicks and keys to itself, so that the list around it
/// does not select, open or delete while somebody types.
pub(super) fn name_field(
    field: &Entity<FieldState>,
    on_cancel: CancelHandler,
    cx: &App,
) -> impl IntoElement {
    let c = &theme::current(cx).colors;
    div()
        .id("row-name")
        .test_support()
        .flex_1()
        .min_w_0()
        .h(px(22.))
        .flex()
        .items_center()
        .rounded(px(5.))
        .border_1()
        .border_color(c.accent)
        .bg(c.bg)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .capture_key_down(move |event, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                on_cancel(window, cx);
            }
        })
        .child(
            Input::new(field)
                .context_menu(field_menu(field))
                .appearance(false)
                .xsmall()
                .text_size(px(13.)),
        )
}

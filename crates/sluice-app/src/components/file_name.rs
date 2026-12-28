//! The first cell of a row of a file list: its icon and its name, or the field for one.

use std::{borrow::Cow, ops::Range};

use sluice_core::{shown_name, shown_text};

use super::{
    FieldState, FileEntry,
    column_header::{CELL_PADDING, NAME_MIN},
    text_menu::field_menu,
};
use crate::theme::{self, HIDDEN_OPACITY};
use gpui_kit::{
    App, Div, ElementId, Entity, HighlightStyle, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Rgba, SharedString, Stateful, Styled as _, StyledText, Svg, Window,
    base::TestSupportExt as _,
    component::{Sizable as _, input::Input},
    div,
    prelude::FluentBuilder as _,
    px,
};

/// How strong the color behind what a filter found is.
const MARK_ALPHA: f32 = 0.34;

/// What Escape does while a name is typed.
pub(super) type CancelHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// A name as it is drawn, whatever the server called the file.
pub(super) fn shown(name: SharedString) -> SharedString {
    let changed = owned(shown_name(&name));
    changed.unwrap_or(name)
}

/// Like [`shown`], for text of several lines that may hold such a name or words of a server.
pub(super) fn shown_lines(text: SharedString) -> SharedString {
    let changed = owned(shown_text(&text));
    changed.unwrap_or(text)
}

fn owned(cleaned: Cow<'_, str>) -> Option<SharedString> {
    match cleaned {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed.into()),
    }
}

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
    StyledText::new(shown(name)).with_highlights(marked.into_iter().map(|range| (range, mark)))
}

/// The first cell, for the icon and the name or its field.
pub(super) fn name_cell(cx: &App) -> Div {
    let text = theme::current(cx).colors.text;
    div()
        .flex_1()
        .min_w(px(NAME_MIN))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(CELL_PADDING - 1.))
        .text_color(text)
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

/// What stays of a note behind a name when the column is narrow.
const NOTE_MIN: f32 = 24.;

/// What makes the icon and name of a row something to drag.
pub(super) type Handle = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// The icon and name of a row, which a row that is not selected is carried by. It is only
/// as wide as what it says: the room beside it belongs to the row.
pub(super) fn handle(
    row: &ElementId,
    entry: &FileEntry,
    carried: Option<Handle>,
    icon: Svg,
    cx: &App,
) -> impl IntoElement + use<> {
    let ok = theme::current(cx).colors.ok;
    let text = marked_name(entry.name.clone(), entry.marked.clone(), cx);
    let note = entry.note.clone().map(|note| {
        div()
            .id(ElementId::from((row.clone(), "note")))
            // It gives way before the name does, down to a sign that there is more.
            .min_w(px(NOTE_MIN))
            .flex_shrink(1000.)
            .truncate()
            .text_color(ok)
            .child(note)
            .test_support()
    });
    let handle = div()
        .id(ElementId::from((row.clone(), "name")))
        .h_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon)
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(entry.hidden, |this| this.opacity(HIDDEN_OPACITY))
                .child(text),
        )
        .children(note);
    match carried {
        Some(carried) => carried(handle),
        None => handle,
    }
    .test_support()
}

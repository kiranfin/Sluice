//! What a search found, as a list that draws only the rows on screen: names, or lines below
//! the name of their file.

use std::{ops::Range, rc::Rc};

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, UniformListScrollHandle, Window,
    base::Button, div, prelude::FluentBuilder as _, px, uniform_list,
};

use sluice_core::FileKind;

use super::Scrolled;
use super::{
    code_editor::without_ligatures,
    file_icon,
    file_name::{marked_name, shown},
    icon,
    surfaces::MONO,
};
use crate::theme;

/// Every row is as high, which the list needs to draw only some of them.
const HEIGHT: f32 = 28.;
/// Room for the number of a line.
const NUMBER: f32 = 44.;

/// One row of the list.
pub enum SearchRow {
    /// A file or folder found by its name.
    Name {
        /// What kind it is.
        kind: FileKind,
        /// Where it is, from the searched folder on.
        path: SharedString,
        /// Where the typed text stands in it, as ranges of bytes.
        marks: Vec<Range<usize>>,
    },
    /// The file whose lines follow.
    File {
        /// Where it is, from the searched folder on.
        path: SharedString,
        /// How many of its lines follow.
        hits: SharedString,
    },
    /// A line of a file.
    Line {
        /// Its number.
        number: SharedString,
        /// The line.
        text: SharedString,
        /// Where the typed text stands in it, as ranges of bytes.
        marks: Vec<Range<usize>>,
    },
}

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The rows from `row`, `count` of them, the one at `current` marked. `scroll` belongs to the
/// view, and `on_pick` gets the row that was clicked.
pub fn search_hits(
    count: usize,
    current: Option<usize>,
    scroll: &UniformListScrollHandle,
    row: impl Fn(usize, &App) -> Option<SearchRow> + 'static,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_pick: PickHandler = Rc::new(on_pick);
    let rows = uniform_list("search-hits", count, move |range: Range<usize>, _, cx| {
        range
            .filter_map(|index| {
                let row = row(index, cx)?;
                let chosen = current == Some(index);
                Some(line(index, row, chosen, Rc::clone(&on_pick), cx))
            })
            .collect()
    });
    div()
        .size_full()
        .pl(px(6.))
        .py(px(6.))
        .child(Scrolled::rows("search-hits", rows, scroll).size_full())
        .into_any_element()
}

fn line(index: usize, row: SearchRow, current: bool, on_pick: PickHandler, cx: &App) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let (said, parts): (SharedString, Vec<AnyElement>) = match row {
        SearchRow::Name { kind, path, marks } => {
            let icon = file_icon(kind, cx);
            let name = div().min_w_0().truncate();
            let name = name.child(marked_name(path.clone(), marks, cx));
            (path, vec![icon.into_any_element(), name.into_any_element()])
        }
        SearchRow::File { path, hits } => return file_row(index, path, hits, cx),
        SearchRow::Line {
            number,
            text,
            marks,
        } => {
            let said = SharedString::from(format!("{number}: {text}"));
            let written = number;
            let number = div().w(px(NUMBER)).flex_shrink_0().flex().justify_end();
            let number = number.text_color(c.muted).child(written);
            let text = div()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .font_features(without_ligatures())
                .text_size(px(12.))
                .child(marked_name(text, marks, cx));
            (
                said,
                vec![number.into_any_element(), text.into_any_element()],
            )
        }
    };
    let (selection, control) = (c.selection, c.control);
    Button::new(("search-hit", index))
        .accessibility_label(said)
        .role(Role::ListBoxOption)
        .aria_selected(current)
        .when(
            current,
            gpui_kit::StatefulInteractiveElement::aria_active_descendant,
        )
        .selected(current)
        // The list keeps the keyboard, so that the arrows go on from the clicked row.
        .focusable(false)
        .w_full()
        .h(px(HEIGHT))
        .justify_start()
        .overflow_hidden()
        .gap(px(9.))
        .px(px(9.))
        .rounded(px(6.))
        .when(current, |this| this.bg(selection))
        .hover(move |style| if current { style } else { style.bg(control) })
        .on_click(move |_, window, cx| on_pick(index, window, cx))
        .children(parts)
        .into_any_element()
}

fn file_row(index: usize, path: SharedString, hits: SharedString, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .id(("search-file", index))
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .items_center()
        .gap(px(9.))
        .px(px(9.))
        .child(icon("code", c.muted))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(shown(path)),
        )
        .child(div().flex_shrink_0().text_color(c.muted).child(hits))
        .into_any_element()
}

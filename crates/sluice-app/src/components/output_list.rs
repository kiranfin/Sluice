//! What a program writes, as a list that draws only the lines on screen and follows the
//! newest one until the reader scrolls up.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ListAlignment, ListState,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, list, prelude::FluentBuilder as _, px,
};

use super::{code_editor::without_ligatures, surfaces::MONO};
use crate::{strings, theme};

/// How far beyond the screen lines are measured ahead.
const OVERDRAW: f32 = 200.;

/// One row of the list.
pub enum OutputRow {
    /// What was run, above its output.
    Command(SharedString),
    /// A line the program wrote.
    Line {
        /// Its text.
        text: SharedString,
        /// Whether it is error output.
        error: bool,
    },
    /// Something about the run.
    Said(SharedString),
    /// Why the run went wrong.
    Wrong(SharedString),
    /// Something to keep in mind.
    Warning(SharedString),
}

/// The position of a list with `rows` rows that stays at its end.
#[must_use]
pub fn output_state(rows: usize) -> ListState {
    let state = ListState::new(rows, ListAlignment::Top, px(OVERDRAW));
    state.set_follow_mode(gpui_kit::FollowMode::Tail);
    state
}

/// The rows of `state`, each asked for when it comes into view.
pub fn output_list(
    state: ListState,
    row: impl Fn(usize, &App) -> Option<OutputRow> + 'static,
    cx: &App,
) -> AnyElement {
    let background = theme::current(cx).colors.code_surface();
    let rows = list(state, move |index, _: &mut Window, cx: &mut App| {
        row(index, cx).map_or_else(
            || div().into_any_element(),
            |row| output_row(index, row, cx),
        )
    });
    div()
        .id("output")
        .size_full()
        .px(px(2.))
        .pb(px(2.))
        .child(
            div()
                .size_full()
                .py(px(6.))
                .rounded(px(8.))
                .bg(background)
                .child(rows.size_full()),
        )
        .test_support()
        .into_any_element()
}

fn output_row(index: usize, row: OutputRow, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (text, color, mono, marked) = match row {
        OutputRow::Command(text) => (text, c.muted, true, false),
        OutputRow::Line { text, error } => (text, c.text, true, error),
        OutputRow::Said(text) => (text, c.muted, false, false),
        OutputRow::Wrong(text) => (text, c.bad, false, false),
        OutputRow::Warning(text) => (text, c.status_changed, false, false),
    };
    // An empty line keeps its height.
    let text = if text.is_empty() { " ".into() } else { text };
    let read: SharedString = if marked {
        strings::error_line(&text).into()
    } else {
        text.clone()
    };
    div()
        .id(("output-line", index))
        .test_support()
        .role(Role::Paragraph)
        .aria_label(read)
        .w_full()
        .px(px(10.))
        .border_l_2()
        .border_color(if marked {
            c.bad.into()
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(color)
        .when(mono, |this| {
            let this = this.font_family(MONO).font_features(without_ligatures());
            this.text_size(px(12.))
        })
        .when(!mono, |this| this.py(px(3.)))
        .child(text)
        .into_any_element()
}

/// What stands in place of the list while there is nothing to list.
pub fn output_said(text: &'static str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .id("output-empty")
        .test_support()
        .role(Role::Paragraph)
        .aria_label(text)
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .text_color(muted)
        .children(text.lines().map(|line| div().child(line)))
        .into_any_element()
}

//! What a program writes, as a list that draws only the lines on screen and follows the
//! newest one until the reader scrolls up.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ListAlignment, ListState,
    ParentElement as _, Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, base::TestSupportExt as _, div, list, prelude::FluentBuilder as _, px,
};
use sluice_core::LogLevel;

use super::{GUTTER, Scrolled};
use super::{
    code_editor::without_ligatures,
    file_name::{marked_name, shown_lines},
    surfaces::MONO,
};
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
    /// A line of a followed file.
    Log {
        /// Its text.
        text: SharedString,
        /// How serious it is.
        level: Option<LogLevel>,
        /// The parts a filter found, as ranges of bytes.
        marked: Vec<Range<usize>>,
    },
    /// Something about a followed file, between its lines.
    Note(SharedString),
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
    let barred = state.clone();
    let rows = list(state, move |index, _: &mut Window, cx: &mut App| {
        row(index, cx).map_or_else(
            || div().into_any_element(),
            |row| output_row(index, row, cx),
        )
    });
    let held = div().size_full().pr(px(GUTTER)).child(rows.size_full());
    let rows = Scrolled::around("output-rows", held, &barred).size_full();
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
                .child(rows),
        )
        .test_support()
        .into_any_element()
}

/// How one row looks.
struct Look {
    text: SharedString,
    color: Rgba,
    /// The letters of a terminal, for what a program wrote.
    mono: bool,
    /// The color of the line beside a row that stands out.
    bar: Option<Rgba>,
    /// What a screen reader says, if the text alone is not enough.
    said: Option<String>,
    marked: Vec<Range<usize>>,
    centered: bool,
}

fn look(row: OutputRow, cx: &App) -> Look {
    let c = &theme::current(cx).colors;
    let plain = |text, color, mono| Look {
        text,
        color,
        mono,
        bar: None,
        said: None,
        marked: Vec::new(),
        centered: false,
    };
    match row {
        OutputRow::Command(text) => plain(text, c.muted, true),
        OutputRow::Line { text, error: false } => plain(text, c.text, true),
        OutputRow::Line { text, error: true } => Look {
            bar: Some(c.bad),
            said: Some(strings::error_line(&text)),
            ..plain(text, c.text, true)
        },
        OutputRow::Said(text) => plain(text, c.muted, false),
        OutputRow::Wrong(text) => plain(text, c.bad, false),
        OutputRow::Warning(text) => plain(text, c.status_changed, false),
        OutputRow::Log {
            text,
            level,
            marked,
        } => {
            let (color, bar, said) = match level {
                Some(LogLevel::Error) => (c.bad, Some(c.bad), Some(strings::failure_line(&text))),
                Some(LogLevel::Warning) => {
                    let said = Some(strings::warning_line(&text));
                    (c.status_changed, Some(c.status_changed), said)
                }
                Some(LogLevel::Debug) => (c.muted, None, None),
                Some(LogLevel::Info) | None => (c.text, None, None),
            };
            Look {
                bar,
                said,
                marked,
                ..plain(text, color, true)
            }
        }
        OutputRow::Note(text) => Look {
            centered: true,
            ..plain(text, c.muted, false)
        },
    }
}

fn output_row(index: usize, row: OutputRow, cx: &App) -> AnyElement {
    let look = look(row, cx);
    // An empty line keeps its height.
    let text = if look.text.is_empty() {
        " ".into()
    } else {
        look.text
    };
    let said = look.said.map_or_else(|| text.clone(), SharedString::from);
    div()
        .id(("output-line", index))
        .test_support()
        .role(Role::Paragraph)
        .aria_label(said)
        .w_full()
        .px(px(10.))
        .border_l_2()
        .border_color(
            look.bar
                .map_or_else(gpui_kit::transparent_black, Into::into),
        )
        .text_color(look.color)
        .when(look.mono, |this| {
            let this = this.font_family(MONO).font_features(without_ligatures());
            this.text_size(px(12.))
        })
        .when(!look.mono, |this| this.py(px(3.)))
        .when(look.centered, |this| this.text_center().text_size(px(12.)))
        .child(marked_name(text, look.marked, cx))
        .into_any_element()
}

/// What stands in place of the list while there is nothing to list.
pub fn output_said(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    output_offer(text, None, cx)
}

/// Like [`output_said`], with a button below for what can be done about it.
pub fn output_offer(
    text: impl Into<SharedString>,
    offer: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let text = shown_lines(text.into());
    let muted = theme::current(cx).colors.muted;
    div()
        .id("output-empty")
        .test_support()
        .role(Role::Paragraph)
        .aria_label(text.clone())
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .text_color(muted)
        .children(text.lines().map(|line| div().child(line.to_owned())))
        .children(offer)
        .into_any_element()
}

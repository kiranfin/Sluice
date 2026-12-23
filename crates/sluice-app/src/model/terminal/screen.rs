//! The emulated screen: it reads what the shell writes and keeps the lines that scrolled
//! away.

mod image;
mod link;
#[cfg(test)]
mod tests;

use std::time::Instant;

use alacritty_terminal::{
    Term,
    event::{Event, EventListener},
    grid::{Dimensions, Scroll},
    index::{Column, Line, Point, Side},
    selection::{Selection, SelectionType},
    term::{Config, Osc52, TermMode},
    vte::ansi::Processor,
};
use sluice_core::TerminalSize;
use sluice_remote::ShellInput;

pub(crate) use link::ScreenLink;

/// How many lines that scrolled away are kept.
const HISTORY: usize = 10_000;

/// Answers what programs ask the terminal, such as where the cursor is. Everything else it
/// reports is left out on purpose: the server gets no access to the clipboard or the window.
struct Replies(ShellInput);

impl EventListener for Replies {
    fn send_event(&self, event: Event) {
        if let Event::PtyWrite(text) = event {
            self.0.write(text.into_bytes());
        }
    }
}

/// The size in the form the emulator wants it.
struct Area(TerminalSize);

impl Dimensions for Area {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        self.0.rows.into()
    }

    fn columns(&self) -> usize {
        self.0.columns.into()
    }
}

/// A place on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Spot {
    /// Line from the top.
    pub(crate) row: usize,
    /// Column from the left.
    pub(crate) column: usize,
    /// Whether it is the right half of the cell, which decides where a selection ends.
    pub(crate) right_half: bool,
}

/// How much a selection takes at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Grain {
    Character,
    Word,
    Line,
}

/// The emulator with everything it has shown.
pub(crate) struct Screen {
    term: Term<Replies>,
    parser: Processor,
}

impl Screen {
    pub(super) fn new(size: TerminalSize, input: ShellInput) -> Self {
        let config = Config {
            scrolling_history: HISTORY,
            osc52: Osc52::Disabled,
            ..Config::default()
        };
        Self {
            term: Term::new(config, &Area(size), Replies(input)),
            parser: Processor::new(),
        }
    }

    pub(super) fn feed(&mut self, bytes: &[u8]) {
        // A program may announce that it draws several things at once and then die.
        let until = self.parser.sync_timeout().sync_timeout();
        if until.is_some_and(|until| until <= Instant::now()) {
            self.parser.stop_sync(&mut self.term);
        }
        self.parser.advance(&mut self.term, bytes);
    }

    pub(super) fn resize(&mut self, size: TerminalSize) {
        self.term.resize(Area(size));
    }

    /// Whether a full screen program wants other codes for the arrow keys.
    pub(super) fn application_cursor(&self) -> bool {
        self.term.mode().contains(TermMode::APP_CURSOR)
    }

    /// Whether the shell wants to know where a paste starts and ends.
    pub(super) fn bracketed_paste(&self) -> bool {
        self.term.mode().contains(TermMode::BRACKETED_PASTE)
    }

    /// Whether a program fills the screen that has no history, so that the wheel moves in
    /// it with the arrow keys.
    pub(super) fn wheel_as_arrows(&self) -> bool {
        let wanted = TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL;
        self.term.mode().contains(wanted)
    }

    /// Scrolls back by `lines`, or forward if negative.
    pub(crate) fn scroll(&mut self, lines: i32) {
        self.term.scroll_display(Scroll::Delta(lines));
    }

    /// Scrolls back or forward by a screen.
    pub(crate) fn scroll_page(&mut self, back: bool) {
        let scroll = if back {
            Scroll::PageUp
        } else {
            Scroll::PageDown
        };
        self.term.scroll_display(scroll);
    }

    pub(super) fn scroll_to_end(&mut self) {
        self.term.scroll_display(Scroll::Bottom);
    }

    /// The place in the history that is at `spot` on screen.
    fn point(&self, spot: Spot) -> Point {
        let offset = i32::try_from(self.term.grid().display_offset()).unwrap_or(0);
        let row = spot.row.min(self.term.screen_lines().saturating_sub(1));
        let line = i32::try_from(row).unwrap_or(0) - offset;
        let column = spot.column.min(self.term.columns().saturating_sub(1));
        Point::new(Line(line), Column(column))
    }

    fn side(spot: Spot) -> Side {
        if spot.right_half {
            Side::Right
        } else {
            Side::Left
        }
    }

    /// Starts a selection at `spot`, dropping the last one.
    pub(crate) fn select(&mut self, spot: Spot, grain: Grain) {
        let kind = match grain {
            Grain::Character => SelectionType::Simple,
            Grain::Word => SelectionType::Semantic,
            Grain::Line => SelectionType::Lines,
        };
        let selection = Selection::new(kind, self.point(spot), Self::side(spot));
        self.term.selection = Some(selection);
    }

    /// Stretches the selection to `spot`.
    pub(crate) fn select_to(&mut self, spot: Spot) {
        let (point, side) = (self.point(spot), Self::side(spot));
        if let Some(selection) = &mut self.term.selection {
            selection.update(point, side);
        }
    }

    pub(super) fn clear_selection(&mut self) {
        self.term.selection = None;
    }

    /// The selected text, if anything is selected.
    pub(crate) fn selected_text(&self) -> Option<String> {
        let text = self.term.selection_to_string()?;
        (!text.is_empty()).then_some(text)
    }
}

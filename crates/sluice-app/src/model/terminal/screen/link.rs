//! The web address under the pointer, also one that runs over several lines.

use std::ops::Range;

use alacritty_terminal::{
    grid::Dimensions,
    index::{Column, Line, Point},
    term::cell::Flags,
};
use sluice_core::link_at;

use super::{Screen, Spot};

/// How many wrapped lines are put together at most, in either direction.
const WRAPPED: usize = 20;

/// A web address on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScreenLink {
    /// Where it leads.
    pub(crate) url: String,
    /// The columns it covers, for each line on screen.
    pub(crate) cells: Vec<(usize, Range<usize>)>,
}

impl Screen {
    /// Whether the line goes on in the next one without a line break.
    fn wraps(&self, line: Line) -> bool {
        let last = Column(self.term.columns() - 1);
        self.term.grid()[line][last].flags.contains(Flags::WRAPLINE)
    }

    /// The characters of the line that `line` is a part of, with their places.
    fn whole_line(&self, line: Line) -> Vec<(char, Point)> {
        let grid = self.term.grid();
        let (mut first, mut last) = (line, line);
        for _ in 0..WRAPPED {
            if first > grid.topmost_line() && self.wraps(first - 1) {
                first -= 1;
            }
            if last < grid.bottommost_line() && self.wraps(last) {
                last += 1;
            }
        }
        let mut chars = Vec::new();
        for number in first.0..=last.0 {
            for column in 0..self.term.columns() {
                let point = Point::new(Line(number), Column(column));
                let cell = &grid[point.line][point.column];
                if !cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                    chars.push((cell.c, point));
                }
            }
        }
        chars
    }

    /// The web address at `spot`, if there is one.
    pub(crate) fn link(&self, spot: Spot) -> Option<ScreenLink> {
        let point = self.point(spot);
        let chars = self.whole_line(point.line);
        let at = chars.iter().position(|&(_, place)| place == point)?;
        let text: String = chars.iter().map(|&(c, _)| c).collect();
        let (range, url) = link_at(&text, at)?;
        let offset = i32::try_from(self.term.grid().display_offset()).unwrap_or(0);
        let mut cells: Vec<(usize, Range<usize>)> = Vec::new();
        for &(_, place) in &chars[range] {
            let Ok(row) = usize::try_from(place.line.0 + offset) else {
                continue;
            };
            if row >= self.term.screen_lines() {
                continue;
            }
            match cells.last_mut() {
                Some((last, columns)) if *last == row => columns.end = place.column.0 + 1,
                _ => cells.push((row, place.column.0..place.column.0 + 1)),
            }
        }
        Some(ScreenLink { url, cells })
    }
}

//! Turns the emulator's cells into what is drawn.

use alacritty_terminal::{
    grid::Dimensions,
    term::cell::{Cell as GridCell, Flags},
    vte::ansi::{Color, CursorShape, NamedColor},
};
use sluice_core::{Cell, CellColor, Cursor, CursorKind, Screenful, Style};

use super::Screen;

fn color(color: Color) -> CellColor {
    match color {
        Color::Spec(c) => CellColor::Rgb(c.r, c.g, c.b),
        Color::Indexed(index) => CellColor::Indexed(index),
        Color::Named(NamedColor::Background) => CellColor::Background,
        Color::Named(name) => match u8::try_from(name as usize) {
            Ok(index @ 0..16) => CellColor::Indexed(index),
            _ => CellColor::Text,
        },
    }
}

fn style(flags: Flags) -> Style {
    Style::default()
        .with(Style::BOLD, flags.contains(Flags::BOLD))
        .with(Style::ITALIC, flags.contains(Flags::ITALIC))
        .with(Style::UNDERLINE, flags.intersects(Flags::ALL_UNDERLINES))
        .with(Style::STRIKEOUT, flags.contains(Flags::STRIKEOUT))
        .with(Style::DIM, flags.contains(Flags::DIM))
}

fn cell(cell: &GridCell, selected: bool) -> Cell {
    let (mut ink, mut fill) = (color(cell.fg), color(cell.bg));
    if cell.flags.contains(Flags::INVERSE) {
        (ink, fill) = (fill, ink);
    }
    if cell.flags.contains(Flags::HIDDEN) {
        ink = fill;
    }
    Cell {
        // A tab stands for itself in the grid and would not draw.
        c: if cell.c.is_control() { ' ' } else { cell.c },
        combining: cell.zerowidth().unwrap_or_default().to_vec(),
        ink,
        fill,
        style: style(cell.flags),
        width: if cell.flags.contains(Flags::WIDE_CHAR) {
            2
        } else {
            1
        },
        selected,
    }
}

impl Screen {
    /// What is on screen now.
    pub(crate) fn image(&self) -> Screenful {
        let content = self.term.renderable_content();
        let above = content.display_offset;
        let offset = i32::try_from(above).unwrap_or(0);
        let lines = self.term.screen_lines();
        let row_of = |line: i32| {
            let row = usize::try_from(line + offset).ok()?;
            (row < lines).then_some(row)
        };
        let mut rows = vec![Vec::with_capacity(self.term.columns()); lines];
        for indexed in content.display_iter {
            // The second half of a wide character is drawn with the first.
            if indexed.cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            let selected = content
                .selection
                .is_some_and(|selection| selection.contains(indexed.point));
            if let Some(row) = row_of(indexed.point.line.0) {
                rows[row].push(cell(indexed.cell, selected));
            }
        }
        let kind = match content.cursor.shape {
            CursorShape::Block | CursorShape::HollowBlock => Some(CursorKind::Block),
            CursorShape::Underline => Some(CursorKind::Underline),
            CursorShape::Beam => Some(CursorKind::Beam),
            CursorShape::Hidden => None,
        };
        let point = content.cursor.point;
        let cursor = kind.zip(row_of(point.line.0)).map(|(kind, row)| Cursor {
            row,
            column: point.column.0,
            kind,
        });
        Screenful {
            rows,
            cursor,
            above,
            history: self.term.grid().history_size(),
        }
    }
}

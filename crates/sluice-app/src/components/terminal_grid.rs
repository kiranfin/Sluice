//! The cells of a terminal, drawn at fixed places.

mod colors;
mod paint;

use std::ops::Range;

use gpui_kit::{
    App, Bounds, IntoElement, Pixels, Point, Size, Styled as _, Window, canvas, font, point, px,
    size,
};
use sluice_core::{Screenful, TerminalSize};

const FONT: &str = "Geist Mono";
const FONT_SIZE: f32 = 13.;
const LINE_HEIGHT: f32 = 18.;

/// Where the cells of a grid are on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridGeometry {
    /// Top left corner of the first cell.
    pub origin: Point<Pixels>,
    /// Size of one cell.
    pub cell: Size<Pixels>,
    /// How many cells fit.
    pub size: TerminalSize,
}

impl GridGeometry {
    fn measure(bounds: Bounds<Pixels>, window: &mut Window) -> Self {
        let text = window.text_system();
        let id = text.resolve_font(&font(FONT));
        let width = text
            .advance(id, px(FONT_SIZE), 'M')
            .map_or(px(FONT_SIZE * 0.6), |advance| advance.width);
        let cell = size(width, px(LINE_HEIGHT));
        // At least two columns, which a wide character needs. Windows are far smaller
        // than the largest number that fits.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count =
            |room: Pixels, each: Pixels, least: u16| ((room / each).floor() as u16).max(least);
        Self {
            origin: bounds.origin,
            cell,
            size: TerminalSize {
                columns: count(bounds.size.width, cell.width, 2),
                rows: count(bounds.size.height, cell.height, 1),
            },
        }
    }

    /// The top left corner of a cell.
    #[must_use]
    pub fn corner(&self, row: usize, column: usize) -> Point<Pixels> {
        point(
            self.origin.x + self.cell.width * column,
            self.origin.y + self.cell.height * row,
        )
    }

    /// The row and column under `position`, or the nearest one, and whether it is the
    /// right half of that cell.
    #[must_use]
    pub fn cell_at(&self, position: Point<Pixels>) -> (usize, usize, bool) {
        // Cut to the grid first, so that the casts cannot lose anything.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let index = |offset: f32, count: u16| {
            (offset.max(0.) as usize).min(usize::from(count).saturating_sub(1))
        };
        let across = (position.x - self.origin.x) / self.cell.width;
        let down = (position.y - self.origin.y) / self.cell.height;
        let column = index(across, self.size.columns);
        let right = across >= f32::from(self.size.columns) || across.fract() >= 0.5;
        (index(down, self.size.rows), column, right && across > 0.)
    }

    /// Whether `position` is above the grid, below it or on it: 1, -1 or 0. A selection
    /// dragged out of the grid scrolls that way.
    #[must_use]
    pub fn beyond(&self, position: Point<Pixels>) -> i32 {
        let bottom = self.origin.y + self.cell.height * usize::from(self.size.rows);
        if position.y < self.origin.y {
            1
        } else if position.y > bottom {
            -1
        } else {
            0
        }
    }
}

/// What a grid draws.
#[derive(Default)]
pub struct GridContent {
    /// Cells, cursor and how far it is scrolled.
    pub screen: Screenful,
    /// Whether the keyboard is here, which fills the cursor.
    pub focused: bool,
    /// The columns to underline, for each line.
    pub marked: Vec<(usize, Range<usize>)>,
}

/// Fills its room with cells. `on_paint` learns where they are and may register what
/// takes the input.
pub fn terminal_grid(
    content: GridContent,
    on_paint: impl FnOnce(GridGeometry, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        |bounds, window, cx| {
            // The terminal moves by whole lines, so the wheel is not spread over frames here.
            super::keep_wheel_raw(bounds, window, cx);
            GridGeometry::measure(bounds, window)
        },
        move |_, geometry, window, cx| {
            paint::grid(&content, &geometry, window, cx);
            on_paint(geometry, window, cx);
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry() -> GridGeometry {
        GridGeometry {
            origin: point(px(10.), px(20.)),
            cell: size(px(8.), px(18.)),
            size: TerminalSize {
                columns: 10,
                rows: 3,
            },
        }
    }

    #[test]
    fn finds_the_cell_under_the_pointer() {
        let grid = geometry();
        assert_eq!(grid.cell_at(point(px(11.), px(21.))), (0, 0, false));
        assert_eq!(grid.cell_at(point(px(32.), px(57.))), (2, 2, true));
        assert_eq!(grid.cell_at(point(px(0.), px(0.))), (0, 0, false));
        assert_eq!(grid.cell_at(point(px(500.), px(500.))), (2, 9, true));
    }

    #[test]
    fn knows_when_the_pointer_has_left_above_or_below() {
        let grid = geometry();
        assert_eq!(grid.beyond(point(px(50.), px(5.))), 1);
        assert_eq!(grid.beyond(point(px(50.), px(40.))), 0);
        assert_eq!(grid.beyond(point(px(50.), px(90.))), -1);
    }
}

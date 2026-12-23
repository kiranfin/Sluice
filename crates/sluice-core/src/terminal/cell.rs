//! What one character on the screen of a terminal looks like.

/// How many columns and rows a terminal has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    /// Characters in a line.
    pub columns: u16,
    /// Lines on screen.
    pub rows: u16,
}

impl Default for TerminalSize {
    fn default() -> Self {
        Self {
            columns: 80,
            rows: 24,
        }
    }
}

/// A color as a program asks for it. The theme decides what it looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CellColor {
    /// The usual color of text.
    #[default]
    Text,
    /// The usual color behind it.
    Background,
    /// One of the 256 numbered colors.
    Indexed(u8),
    /// An exact color.
    Rgb(u8, u8, u8),
}

/// How the character is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style(u8);

impl Style {
    /// Heavier strokes.
    pub const BOLD: Self = Self(1);
    /// Slanted.
    pub const ITALIC: Self = Self(2);
    /// A line below.
    pub const UNDERLINE: Self = Self(4);
    /// A line through.
    pub const STRIKEOUT: Self = Self(8);
    /// Fainter than usual.
    pub const DIM: Self = Self(16);

    /// Adds `other` if `wanted`.
    #[must_use]
    pub fn with(self, other: Self, wanted: bool) -> Self {
        if wanted { Self(self.0 | other.0) } else { self }
    }

    /// Whether everything in `other` is set.
    #[must_use]
    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// One character on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// The character, a space where nothing was written.
    pub c: char,
    /// Accents and the like that are drawn on top of it.
    pub combining: Vec<char>,
    /// Color of the character.
    pub ink: CellColor,
    /// Color behind it.
    pub fill: CellColor,
    /// How it is written.
    pub style: Style,
    /// How many columns it takes: two for wide characters such as most of Chinese.
    pub width: u8,
    /// Whether it is part of what is selected.
    pub selected: bool,
}

/// The shape of the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKind {
    /// The whole cell.
    Block,
    /// A line below.
    Underline,
    /// A line on the left.
    Beam,
}

/// Where the next character goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Line on screen, from the top.
    pub row: usize,
    /// Column from the left.
    pub column: usize,
    /// What it looks like.
    pub kind: CursorKind,
}

/// What is on screen at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Screenful {
    /// The lines from the top. A wide character stands for two columns.
    pub rows: Vec<Vec<Cell>>,
    /// The cursor, unless it is hidden or scrolled out of sight.
    pub cursor: Option<Cursor>,
    /// How many lines the view is scrolled back.
    pub above: usize,
    /// How many lines have scrolled away and can be scrolled back to.
    pub history: usize,
}

/// The colors 16 to 255 of the xterm palette, which no theme changes: a cube of 6x6x6
/// colors and 24 shades of grey. `None` for the 16 named ones before them.
#[must_use]
pub fn xterm_rgb(index: u8) -> Option<(u8, u8, u8)> {
    match index {
        0..16 => None,
        16..232 => {
            let n = index - 16;
            let level = |step: u8| if step == 0 { 0 } else { 55 + 40 * step };
            Some((level(n / 36), level(n / 6 % 6), level(n % 6)))
        }
        _ => {
            let grey = 8 + 10 * (index - 232);
            Some((grey, grey, grey))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbered_colors_follow_xterm() {
        assert_eq!(xterm_rgb(15), None);
        assert_eq!(xterm_rgb(16), Some((0, 0, 0)));
        assert_eq!(xterm_rgb(196), Some((255, 0, 0)));
        assert_eq!(xterm_rgb(231), Some((255, 255, 255)));
        assert_eq!(xterm_rgb(232), Some((8, 8, 8)));
        assert_eq!(xterm_rgb(255), Some((238, 238, 238)));
    }

    #[test]
    fn styles_add_up() {
        let style = Style::default()
            .with(Style::BOLD, true)
            .with(Style::DIM, false);
        assert!(style.has(Style::BOLD));
        assert!(!style.has(Style::DIM));
    }
}

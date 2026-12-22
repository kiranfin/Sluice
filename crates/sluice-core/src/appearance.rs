//! What the user can change about the look of the app.

/// Color scheme of the whole app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorScheme {
    /// Neutral dark.
    #[default]
    Graphit,
    /// Violet dark.
    Aubergine,
    /// Light.
    Hell,
}

/// Color of main buttons and progress bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    /// Follows the color scheme.
    #[default]
    Neutral,
    /// Blue.
    Blue,
    /// Peach.
    Peach,
}

/// How tightly file lists are packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// Most files on screen.
    Compact,
    /// The default.
    #[default]
    Normal,
    /// Most room per file.
    Airy,
}

impl Density {
    /// Height of one file row in pixels.
    #[must_use]
    pub const fn row_height(self) -> u16 {
        match self {
            Self::Compact => 36,
            Self::Normal => 46,
            Self::Airy => 56,
        }
    }

    /// Edge length of the file type tile in pixels.
    #[must_use]
    pub const fn tile_size(self) -> u16 {
        match self {
            Self::Compact => 24,
            Self::Normal => 30,
            Self::Airy => 34,
        }
    }
}

/// Font of the user interface. The terminal keeps its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Typeface {
    /// Geist, built into the app.
    #[default]
    Geist,
    /// Figtree, built into the app.
    Figtree,
    /// Segoe UI, part of Windows.
    SegoeUi,
}

impl Typeface {
    /// Family name the font is registered under.
    #[must_use]
    pub const fn family(self) -> &'static str {
        match self {
            Self::Geist => "Geist",
            Self::Figtree => "Figtree",
            Self::SegoeUi => "Segoe UI",
        }
    }
}

/// All look settings together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Appearance {
    /// Color scheme.
    pub scheme: ColorScheme,
    /// Accent color.
    pub accent: Accent,
    /// Row height.
    pub density: Density,
    /// Font.
    pub typeface: Typeface,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denser_lists_have_lower_rows_and_smaller_tiles() {
        let densities = [Density::Compact, Density::Normal, Density::Airy];
        assert!(densities.windows(2).all(|pair| {
            pair[0].row_height() < pair[1].row_height() && pair[0].tile_size() < pair[1].tile_size()
        }));
    }

    #[test]
    fn tiles_fit_into_their_rows() {
        for density in [Density::Compact, Density::Normal, Density::Airy] {
            assert!(density.tile_size() < density.row_height());
        }
    }
}

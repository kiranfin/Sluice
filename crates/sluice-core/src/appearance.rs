//! What the user can change about the look of the app.

use serde::{Deserialize, Serialize};

/// Color scheme of the whole app.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ColorScheme {
    /// Neutral dark.
    #[default]
    Graphit,
    /// Violet dark.
    Aubergine,
    /// Light.
    Hell,
    /// One of the user's own, by the name of its file.
    Own(String),
}

/// Color of main buttons and progress bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Density {
    /// Most files on screen, as in other desktop programs.
    #[default]
    Compact,
    /// In between.
    Normal,
    /// Most room per file.
    Airy,
}

impl Density {
    /// Height of one file row in pixels.
    #[must_use]
    pub const fn row_height(self) -> u16 {
        match self {
            Self::Compact => 26,
            Self::Normal => 32,
            Self::Airy => 38,
        }
    }
}

/// Font of the user interface. The terminal keeps its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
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
    fn denser_lists_have_lower_rows() {
        let densities = [Density::Compact, Density::Normal, Density::Airy];
        assert!(densities.is_sorted_by_key(|density| density.row_height()));
    }
}

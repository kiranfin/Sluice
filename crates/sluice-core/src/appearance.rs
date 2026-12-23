//! What the user can change about the look of the app.

use serde::{Deserialize, Serialize};

use crate::AccentColor;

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
    /// Deep blue dark.
    Mitternacht,
    /// Green dark.
    Wald,
    /// Brown dark.
    Espresso,
    /// Pure black.
    Schwarz,
    /// Warm light.
    Sand,
    /// Cool light.
    Nebel,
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
    /// One of the user's own, from the color wheel.
    #[serde(untagged)]
    Custom(AccentColor),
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
    fn an_accent_is_saved_by_name_or_as_its_color_code() {
        let own = Accent::Custom(AccentColor::new(0x33, 0x66, 0xCC));
        for (accent, saved) in [(Accent::Blue, r#""Blue""#), (own, r##""#3366CC""##)] {
            assert_eq!(serde_json::to_string(&accent).unwrap(), saved);
            assert_eq!(serde_json::from_str::<Accent>(saved).unwrap(), accent);
        }
        assert!(serde_json::from_str::<Accent>(r#""Purple""#).is_err());
    }

    #[test]
    fn denser_lists_have_lower_rows() {
        let densities = [Density::Compact, Density::Normal, Density::Airy];
        assert!(densities.is_sorted_by_key(|density| density.row_height()));
    }
}

//! Color tokens of the Sluice design system, one JSON file per color scheme.

use gpui_kit::Rgba;
use serde::Deserialize;
use sluice_core::{Accent, ColorScheme};

const GRAPHIT: &str = include_str!("../../themes/graphit.json");
const AUBERGINE: &str = include_str!("../../themes/aubergine.json");
const HELL: &str = include_str!("../../themes/hell.json");

/// A background color and the color of text or icons on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    /// Background.
    pub fill: Rgba,
    /// Text and icons.
    pub ink: Rgba,
}

macro_rules! palette {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {
        /// All colors of one look, named like the design system tokens.
        #[derive(Debug, Clone, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct Palette {
            $($(#[$doc])* pub $name: Rgba,)+
            accents: Accents,
        }
    };
}

palette! {
    /// Window background.
    bg,
    /// Panels and cards.
    panel,
    /// Raised areas and hovered rows.
    raised,
    /// Floating surfaces such as the action bar.
    float,
    /// Borders.
    line,
    /// Main text.
    text,
    /// Secondary text.
    muted,
    /// Selected rows.
    selection,
    /// Success.
    ok,
    /// Errors and destructive actions.
    bad,
    /// Main buttons.
    primary,
    /// Text on main buttons.
    primary_ink,
    /// Focus rings and progress.
    accent,
    /// Shadow of floating surfaces.
    shadow,
    /// The current entry in the navigation.
    nav_selected,
    /// Folder tile.
    kind_folder,
    /// Folder icon.
    kind_folder_ink,
    /// Code tile.
    kind_code,
    /// Code icon.
    kind_code_ink,
    /// Picture tile.
    kind_image,
    /// Picture icon.
    kind_image_ink,
    /// Text tile.
    kind_text,
    /// Text icon.
    kind_text_ink,
    /// Configuration tile.
    kind_config,
    /// Configuration icon.
    kind_config_ink,
    /// Tag of a new file.
    tag_new,
    /// Text of that tag.
    tag_new_ink,
    /// Tag of a changed file.
    tag_changed,
    /// Text of that tag.
    tag_changed_ink,
}

#[derive(Debug, Clone, Deserialize)]
struct Accents {
    blue: AccentColors,
    peach: AccentColors,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct AccentColors {
    primary: Rgba,
    primary_ink: Rgba,
    accent: Rgba,
}

impl Palette {
    /// Reads the colors of a scheme and lays the accent over them.
    ///
    /// # Panics
    ///
    /// Only if a built-in theme file is broken, which a test rules out.
    #[must_use]
    pub fn load(scheme: ColorScheme, accent: Accent) -> Self {
        let source = match scheme {
            ColorScheme::Graphit => GRAPHIT,
            ColorScheme::Aubergine => AUBERGINE,
            ColorScheme::Hell => HELL,
        };
        // The files are part of the program and a test reads every one of them.
        #[allow(clippy::expect_used)]
        let mut palette: Self = serde_json::from_str(source).expect("built-in theme file");
        let colors = match accent {
            Accent::Neutral => return palette,
            Accent::Blue => palette.accents.blue,
            Accent::Peach => palette.accents.peach,
        };
        palette.primary = colors.primary;
        palette.primary_ink = colors.primary_ink;
        palette.accent = colors.accent;
        palette
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHEMES: [ColorScheme; 3] = [
        ColorScheme::Graphit,
        ColorScheme::Aubergine,
        ColorScheme::Hell,
    ];

    #[test]
    fn every_scheme_file_provides_every_token() {
        for scheme in SCHEMES {
            let palette = Palette::load(scheme, Accent::Neutral);
            assert_ne!(palette.text, palette.bg, "{scheme:?}");
        }
    }

    #[test]
    fn an_accent_replaces_the_main_button_colors() {
        for scheme in SCHEMES {
            let neutral = Palette::load(scheme, Accent::Neutral);
            let blue = Palette::load(scheme, Accent::Blue);
            assert_ne!(neutral.primary, blue.primary, "{scheme:?}");
            assert_eq!(neutral.bg, blue.bg, "{scheme:?}");
        }
    }
}

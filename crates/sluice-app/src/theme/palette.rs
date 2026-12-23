//! Color tokens of the Sluice design system, one JSON file per color scheme.

use gpui_kit::Rgba;
use serde::Deserialize;
use sluice_core::{Accent, ColorScheme};

const GRAPHIT: &str = include_str!("../../themes/graphit.json");
const AUBERGINE: &str = include_str!("../../themes/aubergine.json");
const HELL: &str = include_str!("../../themes/hell.json");

/// The schemes that come with Sluice: how a file of the user names them, and their colors.
/// Graphit is first, as the one to fall back to.
pub(super) const BUILT_IN: [(&str, ColorScheme, &str); 3] = [
    ("graphit", ColorScheme::Graphit, GRAPHIT),
    ("aubergine", ColorScheme::Aubergine, AUBERGINE),
    ("hell", ColorScheme::Hell, HELL),
];

macro_rules! palette {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {
        /// All colors of one look, named like the design system tokens.
        #[derive(Debug, Clone, PartialEq, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct Palette {
            $($(#[$doc])* pub $name: Rgba,)+
            /// The 16 colors programs in the terminal pick by number: eight normal ones,
            /// then their bright variants.
            pub ansi: [Rgba; 16],
            accents: Accents,
        }
    };
}

palette! {
    /// Window background.
    bg,
    /// Panels and dialogs.
    panel,
    /// Menus and what is dragged.
    float,
    /// Tint of secondary buttons, hovered rows and path fields. Translucent, so that it
    /// works on every surface.
    control,
    /// The same, under the pointer.
    control_hover,
    /// Borders of fields and menus.
    line,
    /// Borders that have to be seen, such as those of checkboxes.
    line_strong,
    /// Main text.
    text,
    /// Secondary text.
    muted,
    /// Selected rows.
    selection,
    /// Success.
    ok,
    /// Error texts.
    bad,
    /// Main buttons.
    primary,
    /// Text on main buttons.
    primary_ink,
    /// Buttons that destroy something.
    danger,
    /// Text on those.
    danger_ink,
    /// Focus rings, progress and switched on tools.
    accent,
    /// Shadow of floating surfaces.
    shadow,
    /// Dims the window behind a dialog.
    veil,
    /// Folder icon.
    kind_folder,
    /// Code icon.
    kind_code,
    /// Picture icon, also files that are newer on the server.
    kind_image,
    /// Text icon.
    kind_text,
    /// Configuration icon.
    kind_config,
    /// Status of a new file.
    status_new,
    /// Status of a changed file.
    status_changed,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Accents {
    blue: AccentColors,
    peach: AccentColors,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct AccentColors {
    primary: Rgba,
    primary_ink: Rgba,
    accent: Rgba,
}

impl Palette {
    /// Background of a tool that is switched on.
    #[must_use]
    pub fn switched_on(&self) -> Rgba {
        Rgba {
            a: 0.2,
            ..self.accent
        }
    }

    /// Reads the colors of a built-in scheme and lays the accent over them. The user's own
    /// schemes come from [`super::OwnSchemes`]; here they look like Graphit.
    ///
    /// # Panics
    ///
    /// Only if a built-in theme file is broken, which a test rules out.
    #[must_use]
    pub fn load(scheme: &ColorScheme, accent: Accent) -> Self {
        let built_in = BUILT_IN.iter().find(|(_, known, _)| known == scheme);
        let (.., source) = built_in.unwrap_or(&BUILT_IN[0]);
        // The files are part of the program and a test reads every one of them.
        #[allow(clippy::expect_used)]
        let mut palette: Self = serde_json::from_str(source).expect("built-in theme file");
        palette.apply(accent);
        palette
    }

    /// Lays `accent` over the colors.
    pub(super) fn apply(&mut self, accent: Accent) {
        let colors = match accent {
            Accent::Neutral => return,
            Accent::Blue => self.accents.blue,
            Accent::Peach => self.accents.peach,
        };
        self.primary = colors.primary;
        self.primary_ink = colors.primary_ink;
        self.accent = colors.accent;
    }

    /// Whether the background is bright, which the toolkit's own parts have to know.
    pub(super) fn is_light(&self) -> bool {
        let Rgba { r, g, b, .. } = self.bg;
        0.2126 * r + 0.7152 * g + 0.0722 * b > 0.5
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
            let palette = Palette::load(&scheme, Accent::Neutral);
            assert_ne!(palette.text, palette.bg, "{scheme:?}");
            assert_eq!(
                palette.is_light(),
                scheme == ColorScheme::Hell,
                "{scheme:?}"
            );
        }
    }

    #[test]
    fn an_accent_replaces_the_main_button_colors() {
        for scheme in SCHEMES {
            let neutral = Palette::load(&scheme, Accent::Neutral);
            let blue = Palette::load(&scheme, Accent::Blue);
            assert_ne!(neutral.primary, blue.primary, "{scheme:?}");
            assert_eq!(neutral.bg, blue.bg, "{scheme:?}");
        }
    }
}

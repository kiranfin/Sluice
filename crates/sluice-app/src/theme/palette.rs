//! Color tokens of the Sluice design system, one JSON file per color scheme.

use gpui_kit::Rgba;
use serde::Deserialize;
use sluice_core::{Accent, AccentColor, ColorScheme};

const GRAPHIT: &str = include_str!("../../themes/graphit.json");
const AUBERGINE: &str = include_str!("../../themes/aubergine.json");
const HELL: &str = include_str!("../../themes/hell.json");
const MITTERNACHT: &str = include_str!("../../themes/mitternacht.json");
const WALD: &str = include_str!("../../themes/wald.json");
const ESPRESSO: &str = include_str!("../../themes/espresso.json");
const SCHWARZ: &str = include_str!("../../themes/schwarz.json");
const SAND: &str = include_str!("../../themes/sand.json");
const NEBEL: &str = include_str!("../../themes/nebel.json");

/// The schemes that come with Sluice: how a file of the user names them, and their colors.
/// Graphit is first, as the one to fall back to.
pub(super) const BUILT_IN: [(&str, ColorScheme, &str); 9] = [
    ("graphit", ColorScheme::Graphit, GRAPHIT),
    ("aubergine", ColorScheme::Aubergine, AUBERGINE),
    ("hell", ColorScheme::Hell, HELL),
    ("mitternacht", ColorScheme::Mitternacht, MITTERNACHT),
    ("wald", ColorScheme::Wald, WALD),
    ("espresso", ColorScheme::Espresso, ESPRESSO),
    ("schwarz", ColorScheme::Schwarz, SCHWARZ),
    ("sand", ColorScheme::Sand, SAND),
    ("nebel", ColorScheme::Nebel, NEBEL),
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

    /// What code lies on. In light schemes it is nearly the panel, so that syntax colors
    /// and marked text stand out; the window background is too dark for them there.
    #[must_use]
    pub fn code_surface(&self) -> Rgba {
        if !self.is_light() {
            return self.bg;
        }
        self.bg.blend(Rgba {
            a: 0.6,
            ..self.panel
        })
    }

    /// Behind marked text and search hits in a field: the accent, thin enough to read
    /// through. The selection of the lists cannot be seen there in light schemes. The
    /// toolkit greys this color for every hit and lays it on top of the current one.
    #[must_use]
    pub fn marked_text(&self) -> Rgba {
        Rgba {
            a: 0.22,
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
            Accent::Custom(color) => self.own_accent(color),
        };
        self.primary = colors.primary;
        self.primary_ink = colors.primary_ink;
        self.accent = colors.accent;
    }

    /// Main buttons take the chosen color as it is. Focus rings, progress and icons stand
    /// on the panel, so there its lightness is moved until it can be seen.
    fn own_accent(&self, color: AccentColor) -> AccentColors {
        AccentColors {
            primary: rgba(color),
            primary_ink: rgba(color.ink()),
            accent: rgba(color.readable_on(opaque(self.panel))),
        }
    }

    /// The color of the main buttons, to start the color wheel with.
    #[must_use]
    pub fn main_color(&self) -> AccentColor {
        opaque(self.primary)
    }

    /// Whether the background is bright, which the toolkit's own parts have to know.
    pub(super) fn is_light(&self) -> bool {
        let Rgba { r, g, b, .. } = self.bg;
        0.2126 * r + 0.7152 * g + 0.0722 * b > 0.5
    }
}

fn rgba(color: AccentColor) -> Rgba {
    gpui_kit::rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}

/// A color of a theme without its transparency.
fn opaque(color: Rgba) -> AccentColor {
    let [red, green, blue] = [color.r, color.g, color.b].map(|share| {
        // A share of a color is between nothing and full.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = (share.clamp(0., 1.) * 255.).round() as u8;
        byte
    });
    AccentColor::new(red, green, blue)
}

#[cfg(test)]
mod tests {
    use sluice_core::READABLE;

    use super::*;

    const LIGHT: [ColorScheme; 3] = [ColorScheme::Hell, ColorScheme::Sand, ColorScheme::Nebel];

    fn schemes() -> impl Iterator<Item = ColorScheme> {
        BUILT_IN.iter().map(|(_, scheme, _)| scheme.clone())
    }

    #[test]
    fn every_scheme_file_provides_every_token() {
        for scheme in schemes() {
            let palette = Palette::load(&scheme, Accent::Neutral);
            assert_eq!(palette.is_light(), LIGHT.contains(&scheme), "{scheme:?}");
        }
    }

    #[test]
    fn texts_can_be_read_on_every_surface_they_stand_on() {
        for scheme in schemes() {
            let c = Palette::load(&scheme, Accent::Neutral);
            for (ink, surface) in [c.text, c.muted]
                .into_iter()
                .flat_map(|ink| [(ink, c.bg), (ink, c.panel)])
            {
                let ratio = opaque(ink).contrast(opaque(surface));
                assert!(ratio >= READABLE, "{scheme:?}: {ratio}");
            }
        }
    }

    #[test]
    fn an_accent_replaces_the_main_button_colors() {
        for scheme in schemes() {
            let neutral = Palette::load(&scheme, Accent::Neutral);
            let peach = Palette::load(&scheme, Accent::Peach);
            assert_ne!(neutral.primary, peach.primary, "{scheme:?}");
            assert_eq!(neutral.bg, peach.bg, "{scheme:?}");
        }
    }

    #[test]
    fn a_color_of_ones_own_can_be_seen_in_every_scheme() {
        let colors = [
            "#000000", "#000080", "#FFFF00", "#FFFFFF", "#7F7F7F", "#FF0044",
        ];
        for (scheme, color) in schemes().flat_map(|s| colors.map(|color| (s.clone(), color))) {
            let color = AccentColor::parse(color).unwrap_or(AccentColor::WHITE);
            let c = Palette::load(&scheme, Accent::Custom(color));
            let told = |ink, surface| opaque(ink).contrast(opaque(surface));
            assert_eq!(opaque(c.primary), color, "buttons keep it");
            assert!(
                told(c.primary_ink, c.primary) >= READABLE,
                "{scheme:?} {}",
                color.text()
            );
            assert!(
                told(c.accent, c.panel) >= READABLE,
                "{scheme:?} {}",
                color.text()
            );
        }
    }
}

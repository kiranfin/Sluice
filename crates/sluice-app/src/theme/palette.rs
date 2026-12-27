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

/// What is left of the name, size and date of a hidden file, so that it still can be read.
pub const HIDDEN_OPACITY: f32 = 0.85;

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
mod tests;

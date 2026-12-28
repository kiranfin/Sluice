//! The values each setting offers, for the dialog and for the view menu.

use gpui_kit::SharedString;
use sluice_core::{
    Accent, ColorScheme, Density, EditWith, EditorFontSize, LanguageChoice, Panes, TerminalPlace,
};

use crate::{
    strings::{self, Text},
    theme::OwnSchemes,
};

/// Color schemes by name: the built-in ones and then the user's own.
pub(crate) fn schemes(own: &OwnSchemes) -> Vec<(ColorScheme, SharedString)> {
    let built_in = [
        (ColorScheme::Graphit, strings::SCHEME_GRAPHIT),
        (ColorScheme::Aubergine, strings::SCHEME_AUBERGINE),
        (ColorScheme::Hell, strings::SCHEME_HELL),
        (ColorScheme::Mitternacht, strings::SCHEME_MITTERNACHT),
        (ColorScheme::Wald, strings::SCHEME_WALD),
        (ColorScheme::Espresso, strings::SCHEME_ESPRESSO),
        (ColorScheme::Schwarz, strings::SCHEME_SCHWARZ),
        (ColorScheme::Sand, strings::SCHEME_SAND),
        (ColorScheme::Nebel, strings::SCHEME_NEBEL),
    ];
    let built_in = built_in.map(|(scheme, name)| (scheme, SharedString::from(name)));
    let own = own.names().map(|name| {
        let scheme = ColorScheme::Own(name.to_owned());
        (scheme, SharedString::from(name.to_owned()))
    });
    built_in.into_iter().chain(own).collect()
}

/// What the language can be set to.
pub(super) fn languages() -> [(LanguageChoice, SharedString); 3] {
    [
        (LanguageChoice::System, strings::LANGUAGE_WINDOWS.into()),
        (LanguageChoice::German, strings::LANGUAGE_GERMAN.into()),
        (LanguageChoice::English, strings::LANGUAGE_ENGLISH.into()),
    ]
}

/// Row heights by name.
pub(crate) const DENSITIES: [(Density, Text); 3] = [
    (Density::Compact, strings::DENSITY_COMPACT),
    (Density::Normal, strings::DENSITY_NORMAL),
    (Density::Airy, strings::DENSITY_AIRY),
];

/// What the field for the accent offers; a color of one's own is then set on the wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AccentPick {
    Neutral,
    Blue,
    Peach,
    Own,
}

impl AccentPick {
    /// What the field shows for `accent`.
    pub(super) fn of(accent: Accent) -> Self {
        match accent {
            Accent::Neutral => Self::Neutral,
            Accent::Blue => Self::Blue,
            Accent::Peach => Self::Peach,
            Accent::Custom(_) => Self::Own,
        }
    }
}

pub(super) const ACCENTS: [(AccentPick, Text); 4] = [
    (AccentPick::Neutral, strings::ACCENT_NEUTRAL),
    (AccentPick::Blue, strings::ACCENT_BLUE),
    (AccentPick::Peach, strings::ACCENT_PEACH),
    (AccentPick::Own, strings::ACCENT_OWN),
];

pub(super) const EDIT_WITH: [(EditWith, Text); 2] = [
    (EditWith::BuiltIn, strings::EDIT_WITH_SLUICE),
    (EditWith::External, strings::EDIT_WITH_PROGRAM),
];

pub(super) const EDITOR_SIZES: [(EditorFontSize, &str); 4] = [
    (EditorFontSize::Small, "12"),
    (EditorFontSize::Normal, "13"),
    (EditorFontSize::Large, "14"),
    (EditorFontSize::Larger, "16"),
];

pub(super) const VERSIONS_PER_FILE: [(u32, &str); 4] =
    [(5, "5"), (10, "10"), (25, "25"), (50, "50")];

/// In megabytes.
pub(super) const LARGEST_VERSION: [(u32, &str); 3] = [(5, "5 MB"), (20, "20 MB"), (100, "100 MB")];

/// In megabytes.
pub(super) const VERSIONS_TOTAL: [(u32, &str); 3] =
    [(500, "500 MB"), (1024, "1 GB"), (5120, "5 GB")];

pub(super) const PANES: [(Panes, Text); 2] = [
    (Panes::Both, strings::PANES_BOTH),
    (Panes::ServerOnly, strings::PANES_SERVER),
];

pub(super) const PLACES: [(TerminalPlace, Text); 3] = [
    (TerminalPlace::Bottom, strings::PLACE_BOTTOM),
    (TerminalPlace::Left, strings::PLACE_LEFT),
    (TerminalPlace::Right, strings::PLACE_RIGHT),
];

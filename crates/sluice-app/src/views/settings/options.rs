//! The values each setting offers, for the dialog and for the view menu.

use gpui_kit::SharedString;
use sluice_core::{Accent, ColorScheme, Density, Panes};

use crate::{strings, theme::OwnSchemes};

/// Color schemes by name: the built-in ones and then the user's own.
pub(crate) fn schemes(own: &OwnSchemes) -> Vec<(ColorScheme, SharedString)> {
    let built_in = [
        (ColorScheme::Graphit, strings::SCHEME_GRAPHIT),
        (ColorScheme::Aubergine, strings::SCHEME_AUBERGINE),
        (ColorScheme::Hell, strings::SCHEME_HELL),
    ];
    let built_in = built_in.map(|(scheme, name)| (scheme, SharedString::from(name)));
    let own = own.names().map(|name| {
        let scheme = ColorScheme::Own(name.to_owned());
        (scheme, SharedString::from(name.to_owned()))
    });
    built_in.into_iter().chain(own).collect()
}

/// Row heights by name.
pub(crate) const DENSITIES: [(Density, &str); 3] = [
    (Density::Compact, strings::DENSITY_COMPACT),
    (Density::Normal, strings::DENSITY_NORMAL),
    (Density::Airy, strings::DENSITY_AIRY),
];

pub(super) const ACCENTS: [(Accent, &str); 3] = [
    (Accent::Neutral, strings::ACCENT_NEUTRAL),
    (Accent::Blue, strings::ACCENT_BLUE),
    (Accent::Peach, strings::ACCENT_PEACH),
];

pub(super) const PANES: [(Panes, &str); 2] = [
    (Panes::Both, strings::PANES_BOTH),
    (Panes::ServerOnly, strings::PANES_SERVER),
];

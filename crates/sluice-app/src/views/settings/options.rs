//! The values each setting offers, for the dialog and for the view menu.

use sluice_core::{Accent, ColorScheme, Density, Panes};

use crate::strings;

/// Color schemes by name.
pub(crate) const SCHEMES: [(ColorScheme, &str); 3] = [
    (ColorScheme::Graphit, strings::SCHEME_GRAPHIT),
    (ColorScheme::Aubergine, strings::SCHEME_AUBERGINE),
    (ColorScheme::Hell, strings::SCHEME_HELL),
];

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

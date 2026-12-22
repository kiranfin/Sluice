//! Hands our colors to the UI toolkit, so that its parts match ours.

use std::rc::Rc;

use gpui_kit::{App, component::ThemeConfig};
use serde_json::json;
use sluice_core::ColorScheme;

use super::Theme;

/// Corner radius of the toolkit's own controls.
const RADIUS: u8 = 12;

pub(super) fn apply(theme: &Theme, cx: &mut App) {
    let c = &theme.colors;
    let mode = if theme.appearance.scheme == ColorScheme::Hell {
        "light"
    } else {
        "dark"
    };
    let config = json!({
        "name": "Sluice",
        "mode": mode,
        "font.family": theme.appearance.typeface.family(),
        "font.size": 14,
        "mono_font.family": "Geist Mono",
        "radius": RADIUS,
        "colors": {
            "background": c.bg,
            "foreground": c.text,
            "border": c.line,
            "ring": c.accent,
            "muted.background": c.raised,
            "muted.foreground": c.muted,
            "popover.background": c.float,
            "popover.foreground": c.text,
            "primary.background": c.primary,
            "primary.foreground": c.primary_ink,
            "secondary.background": c.raised,
            "secondary.foreground": c.text,
            "accent.background": c.raised,
            "accent.foreground": c.text,
            "danger.background": c.bad,
            "danger.foreground": c.panel,
            "selection.background": c.selection,
            "title_bar.background": c.bg,
            "title_bar.border": c.bg,
            "scrollbar.thumb.background": c.line,
        }
    });
    match serde_json::from_value::<ThemeConfig>(config) {
        Ok(config) => gpui_kit::component::Theme::global_mut(cx).apply_config(&Rc::new(config)),
        Err(error) => tracing::error!(%error, "the toolkit rejected the theme"),
    }
}

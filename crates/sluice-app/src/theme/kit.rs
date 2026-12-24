//! Hands our colors to the UI toolkit, so that its parts match ours.

use std::rc::Rc;

use gpui_kit::{App, component::ThemeConfig};
use serde_json::{Value, json};

use super::{Palette, Theme};

/// Corner radius of the toolkit's own controls.
const RADIUS: u8 = 11;

pub(super) fn apply(theme: &Theme, cx: &mut App) {
    match config(theme) {
        Ok(config) => gpui_kit::component::Theme::global_mut(cx).apply_config(&Rc::new(config)),
        Err(error) => tracing::error!(%error, "the toolkit rejected the theme"),
    }
}

fn config(theme: &Theme) -> serde_json::Result<ThemeConfig> {
    let c = &theme.colors;
    let mode = if c.is_light() { "light" } else { "dark" };
    let config = json!({
        "name": "Sluice",
        "mode": mode,
        "font.family": theme.appearance.typeface.family(),
        "font.size": 13,
        "mono_font.family": "Geist Mono",
        "radius": RADIUS,
        "colors": {
            "background": c.bg,
            "foreground": c.text,
            "border": c.line,
            "ring": c.accent,
            "muted.background": c.control,
            "muted.foreground": c.muted,
            "popover.background": c.float,
            "popover.foreground": c.text,
            "primary.background": c.primary,
            "primary.foreground": c.primary_ink,
            "secondary.background": c.control,
            "secondary.foreground": c.text,
            "accent.background": c.control,
            "accent.foreground": c.text,
            "danger.background": c.danger,
            "danger.foreground": c.danger_ink,
            "success.background": c.ok,
            "selection.background": c.marked_text(),
            "title_bar.background": c.bg,
            "title_bar.border": c.bg,
            "scrollbar.thumb.background": c.line_strong,
        },
        "highlight": {
            "editor.gutter.background": c.code_surface(),
            "syntax": syntax_colors(c),
        }
    });
    serde_json::from_value(config)
}

/// The colors of code, taken from those every scheme already has: its own schemes need
/// nothing new. The 16 terminal colors have no orange, so numbers use the one of code files.
fn syntax_colors(c: &Palette) -> Value {
    let [_, _, green, yellow, blue, magenta, cyan, ..] = c.ansi;
    let color = |color| json!({ "color": color });
    json!({
        "comment": color(c.muted),
        "string": color(green),
        "keyword": color(magenta),
        "number": color(c.kind_code),
        "function": color(blue),
        "tag": color(blue),
        "property": color(cyan),
        "variable": color(yellow),
    })
}

#[cfg(test)]
mod tests {
    use gpui_kit::Rgba;
    use sluice_core::{Accent, AccentColor, Appearance, READABLE};

    use super::*;
    use crate::{model::COLOR_NAMES, theme::palette::BUILT_IN};

    /// Below this a mark is lost on its surface.
    const SEEN: f32 = 1.2;

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let opaque = |color: Rgba| {
            let [_, red, green, blue] = u32::from(color).rotate_right(8).to_be_bytes();
            AccentColor::new(red, green, blue)
        };
        opaque(a).contrast(opaque(b))
    }

    #[test]
    fn code_and_marks_can_be_seen_in_every_scheme() {
        let accents = [Accent::Neutral, Accent::Blue, Accent::Peach];
        for ((name, scheme, _), accent) in BUILT_IN
            .iter()
            .flat_map(|scheme| accents.map(|accent| (scheme, accent)))
        {
            let c = Palette::load(scheme, accent);
            let surface = c.code_surface();
            let syntax = syntax_colors(&c);
            for part in COLOR_NAMES {
                let color: Rgba = serde_json::from_value(syntax[part]["color"].clone()).unwrap();
                let ratio = contrast(color, surface);
                assert!(ratio >= READABLE, "{name} {accent:?} {part}: {ratio}");
            }
            let marked = surface.blend(c.marked_text());
            let ratio = contrast(marked, surface);
            assert!(ratio >= SEEN, "{name} {accent:?} marked: {ratio}");
        }
    }

    #[test]
    fn line_numbers_lie_on_the_same_surface_as_the_code() {
        for (name, scheme, _) in BUILT_IN {
            let theme = Theme {
                appearance: Appearance::default(),
                colors: Palette::load(&scheme, Accent::Neutral),
            };
            let config = config(&theme).unwrap();
            let gutter = config.highlight.unwrap().editor_gutter_background;
            let ratio = contrast(gutter.unwrap().into(), theme.colors.code_surface());
            assert!(ratio < 1.01, "{name}: {ratio}");
        }
    }

    #[test]
    fn every_scheme_has_a_color_for_every_part_of_code() {
        for (name, scheme, _) in BUILT_IN {
            let theme = Theme {
                appearance: Appearance::default(),
                colors: Palette::load(&scheme, Accent::Neutral),
            };
            let config = config(&theme).unwrap();
            let syntax = config.highlight.unwrap().syntax;
            for part in COLOR_NAMES {
                let style = syntax.style(part);
                assert!(
                    style.and_then(|style| style.color).is_some(),
                    "{name} {part}"
                );
            }
        }
    }
}

//! Which color a cell gets in the active theme.

use gpui_kit::{Rgba, rgb};
use sluice_core::{Cell, CellColor, Style, xterm_rgb};

use crate::theme::Palette;

/// Less contrast than this and text cannot be read.
const READABLE: f32 = 2.;
/// What text needs on a color a program filled in, where the eye has a harder time.
const READABLE_ON_COLOR: f32 = 3.5;
/// How strong faint text is.
const FAINT: f32 = 0.65;

fn color(wanted: CellColor, theme: &Palette) -> Rgba {
    let exact = |(r, g, b): (u8, u8, u8)| rgb(u32::from_be_bytes([0, r, g, b]));
    match wanted {
        CellColor::Text => theme.text,
        CellColor::Background => theme.panel,
        CellColor::Indexed(index) => match xterm_rgb(index) {
            Some(parts) => exact(parts),
            None => theme.ansi[usize::from(index) % theme.ansi.len()],
        },
        CellColor::Rgb(r, g, b) => exact((r, g, b)),
    }
}

/// Brightness as the eye sees it.
fn luminance(color: Rgba) -> f32 {
    let linear = |part: f32| {
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

fn contrast(one: Rgba, other: Rgba) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// `ink`, unless it would vanish into `behind`. Programs pick colors for a dark terminal,
/// which must not turn invisible in the light theme.
fn readable(ink: Rgba, behind: Rgba, needed: f32, theme: &Palette) -> Rgba {
    if contrast(ink, behind) >= needed {
        return ink;
    }
    let other = if contrast(theme.text, behind) >= contrast(theme.panel, behind) {
        theme.text
    } else {
        theme.panel
    };
    if contrast(other, behind) > contrast(ink, behind) {
        other
    } else {
        ink
    }
}

/// The color of the character and the one behind it, `None` where the panel shows.
pub(super) fn of(cell: &Cell, theme: &Palette) -> (Rgba, Option<Rgba>) {
    let fill = if cell.selected {
        Some(theme.selection)
    } else {
        (cell.fill != CellColor::Background).then(|| color(cell.fill, theme))
    };
    let behind = fill.unwrap_or(theme.panel);
    let needed = if fill.is_some() && !cell.selected {
        READABLE_ON_COLOR
    } else {
        READABLE
    };
    // The same color on purpose hides the text, such as a password.
    let mut ink = if cell.ink == cell.fill {
        behind
    } else {
        readable(color(cell.ink, theme), behind, needed, theme)
    };
    if cell.style.has(Style::DIM) {
        ink.a = FAINT;
    }
    (ink, fill)
}

#[cfg(test)]
mod tests {
    use sluice_core::{Accent, ColorScheme};

    use super::*;

    fn cell(ink: CellColor, fill: CellColor) -> Cell {
        Cell {
            c: 'a',
            combining: Vec::new(),
            ink,
            fill,
            style: Style::default(),
            width: 1,
            selected: false,
        }
    }

    #[test]
    fn text_never_vanishes_into_what_is_behind_it() {
        let schemes = [
            ColorScheme::Graphit,
            ColorScheme::Aubergine,
            ColorScheme::Hell,
        ];
        for scheme in schemes {
            let theme = Palette::load(&scheme, Accent::Neutral);
            for ink in 0..16 {
                let drawn = cell(CellColor::Indexed(ink), CellColor::Background);
                let (ink_color, _) = of(&drawn, &theme);
                let ratio = contrast(ink_color, theme.panel);
                assert!(ratio >= READABLE, "{scheme:?} color {ink}: {ratio}");
            }
        }
    }

    #[test]
    fn text_on_a_filled_color_stands_out_clearly() {
        let schemes = [
            ColorScheme::Graphit,
            ColorScheme::Aubergine,
            ColorScheme::Hell,
        ];
        for scheme in schemes {
            let theme = Palette::load(&scheme, Accent::Neutral);
            for fill in 0..16 {
                let drawn = cell(CellColor::Text, CellColor::Indexed(fill));
                let (ink, behind) = of(&drawn, &theme);
                let ratio = behind.map_or(0., |behind| contrast(ink, behind));
                assert!(
                    ratio >= READABLE_ON_COLOR,
                    "{scheme:?} fill {fill}: {ratio}"
                );
            }
        }
    }

    #[test]
    fn the_numbered_colors_beyond_the_named_ones_are_exact() {
        let theme = Palette::load(&ColorScheme::Graphit, Accent::Neutral);
        assert_eq!(color(CellColor::Indexed(196), &theme), rgb(0x00ff_0000));
        assert_eq!(color(CellColor::Indexed(1), &theme), theme.ansi[1]);
    }

    #[test]
    fn hidden_text_stays_hidden() {
        let theme = Palette::load(&ColorScheme::Graphit, Accent::Neutral);
        let (ink, _) = of(&cell(CellColor::Background, CellColor::Background), &theme);
        assert_eq!(ink, theme.panel);
    }
}

//! Sluice's own mark: the app icon's shape in the main color of the theme.

use gpui_kit::{App, Div, ParentElement as _, Rgba, Styled as _, div, px};

use super::icon::icon;
use crate::theme;

/// Corner radius of the tile in parts of its side, as in the app icon.
const ROUNDING: f32 = 56. / 240.;
/// The lower arrow is fainter, as in the app icon.
const BACK_ALPHA: f32 = 0.7;

/// The tile with both arrows, `size` pixels high and wide. Windows shows the app icon in blue,
/// inside the app the mark follows the theme. Two layers, because an SVG has one color here.
pub fn logo(size: f32, cx: &App) -> Div {
    let c = &theme::current(cx).colors;
    let ink = c.primary_ink;
    let back = Rgba {
        a: ink.a * BACK_ALPHA,
        ..ink
    };
    let layer = |name, color| icon(name, color).absolute().inset_0().size(px(size));
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(size * ROUNDING))
        .bg(c.primary)
        .child(layer("logo-out", ink))
        .child(layer("logo-back", back))
}

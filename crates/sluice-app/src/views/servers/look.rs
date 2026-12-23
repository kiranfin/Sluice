//! The rows of the form that choose how a server looks in the lists.

use gpui_kit::{AnyElement, Context, IntoElement as _};
use sluice_core::ServerIcon;

use super::Servers;
use crate::{
    components::{Tile, Tiles, form_row, server_colors, server_icon, swatch},
    strings,
};

impl Servers {
    /// Icon and color; the icons are drawn in the chosen color, as the lists will show them.
    pub(super) fn look_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let colors = server_colors(cx);
        let color = self.form.color.unwrap_or_else(|| self.next_color(cx));
        let chosen_color = usize::from(color) % colors.len();
        let icons = ServerIcon::ALL.map(|icon| Tile {
            label: strings::server_icon_name(icon).into(),
            picture: server_icon(icon, color, cx).into_any_element(),
        });
        let chosen_icon = ServerIcon::ALL
            .iter()
            .position(|&icon| icon == self.form.icon);
        let swatches = colors
            .into_iter()
            .zip(strings::SERVER_COLOR_NAMES)
            .map(|(color, name)| Tile {
                label: name.into(),
                picture: swatch(color),
            });
        let view = cx.entity();
        let pick_icon = Tiles::new(
            "server-icon",
            icons.into(),
            chosen_icon.unwrap_or_default(),
            move |index, _, cx| {
                view.update(cx, |this, cx| {
                    this.form.icon = ServerIcon::ALL[index];
                    cx.notify();
                });
            },
        );
        let view = cx.entity();
        let pick_color = Tiles::new(
            "server-color",
            swatches.collect(),
            chosen_color,
            move |index, _, cx| {
                view.update(cx, |this, cx| {
                    this.form.color = u8::try_from(index).ok();
                    cx.notify();
                });
            },
        );
        [
            form_row(strings::FIELD_ICON, pick_icon),
            form_row(strings::FIELD_COLOR, pick_color),
        ]
    }
}

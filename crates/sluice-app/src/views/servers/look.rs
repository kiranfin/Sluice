//! The rows of the form that choose how a server looks in the lists.

use gpui_kit::{AnyElement, Context, IntoElement as _, Rgba};
use sluice_core::ServerIcon;

use super::Servers;
use crate::{
    components::{Tile, Tiles, form_block, form_row, server_colors, server_icon, swatch},
    strings,
};

/// Icons of the folded row, which leaves room for the arrow behind them.
const FOLDED: usize = 9;

/// The icons to offer. Folded, the chosen one takes the last place if it is not among them.
fn offered(chosen: ServerIcon, all: bool) -> Vec<ServerIcon> {
    if all {
        return ServerIcon::ALL.to_vec();
    }
    let mut icons = ServerIcon::ALL[..FOLDED].to_vec();
    if !icons.contains(&chosen) {
        icons[FOLDED - 1] = chosen;
    }
    icons
}

impl Servers {
    /// Icon and color; the icons are drawn in the chosen color, as the lists will show them.
    pub(super) fn look_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let colors = server_colors(cx);
        let color = self.form.color.unwrap_or_else(|| self.next_color(cx));
        [
            self.icon_row(color, cx),
            Self::color_row(colors, usize::from(color) % colors.len(), cx),
        ]
    }

    fn icon_row(&self, color: u8, cx: &mut Context<Self>) -> AnyElement {
        let (chosen, open) = (self.form.icon, self.form.all_icons);
        let icons = offered(chosen, open);
        let tiles = icons.iter().map(|&icon| Tile {
            label: strings::SERVER_ICON_NAMES[icon as usize].into(),
            picture: server_icon(icon, color, cx).into_any_element(),
        });
        let tiles = tiles.collect();
        let place = icons.iter().position(|&icon| icon == chosen);
        let view = cx.entity();
        let pick = move |index: usize, _: &mut _, cx: &mut gpui_kit::App| {
            view.update(cx, |this, cx| {
                this.form.icon = icons[index];
                // The choice is made, so the list gets out of the way again.
                this.form.all_icons = false;
                cx.notify();
            });
        };
        let label = if open {
            strings::FEWER_ICONS
        } else {
            strings::MORE_ICONS
        };
        let fold = cx.listener(|this, _, _, cx| {
            this.form.all_icons = !this.form.all_icons;
            cx.notify();
        });
        let row = Tiles::new("server-icon", tiles, place.unwrap_or_default(), pick);
        form_block(
            strings::FIELD_ICON,
            row.fold("server-icon-fold", label, open, fold),
        )
    }

    fn color_row(colors: [Rgba; 7], chosen: usize, cx: &mut Context<Self>) -> AnyElement {
        let swatches = colors
            .into_iter()
            .zip(strings::SERVER_COLOR_NAMES)
            .map(|(color, name)| Tile {
                label: name.into(),
                picture: swatch(color),
            });
        let view = cx.entity();
        let tiles = Tiles::new(
            "server-color",
            swatches.collect(),
            chosen,
            move |index, _, cx| {
                view.update(cx, |this, cx| {
                    this.form.color = u8::try_from(index).ok();
                    cx.notify();
                });
            },
        );
        form_row(strings::FIELD_COLOR, tiles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folded_row_always_shows_the_chosen_icon() {
        let last = ServerIcon::ALL[ServerIcon::ALL.len() - 1];

        let folded = offered(last, false);

        assert_eq!((folded.len(), folded[FOLDED - 1]), (FOLDED, last));
        assert_eq!(
            offered(ServerIcon::Server, false),
            ServerIcon::ALL[..FOLDED]
        );
        assert_eq!(offered(last, true), ServerIcon::ALL);
    }
}

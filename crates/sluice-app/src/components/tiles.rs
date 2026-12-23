//! Small square choices shown as pictures, such as the icons and colors of a server.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::icon::hint;
use crate::theme;

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One choice. `label` is its tooltip and its name for screen readers.
pub struct Tile {
    /// What the picture stands for.
    pub label: SharedString,
    /// What is seen.
    pub picture: AnyElement,
}

/// A color as the picture of a tile.
#[must_use]
pub fn swatch(color: Rgba) -> AnyElement {
    div()
        .size(px(14.))
        .rounded(px(14.))
        .bg(color)
        .into_any_element()
}

/// A row of tiles of which exactly one is chosen. It wraps where the row is too narrow.
#[derive(IntoElement)]
pub struct Tiles {
    id: &'static str,
    choices: Vec<Tile>,
    chosen: usize,
    on_pick: PickHandler,
}

impl Tiles {
    /// `on_pick` receives the position of the clicked tile.
    pub fn new(
        id: &'static str,
        tiles: Vec<Tile>,
        chosen: usize,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            choices: tiles,
            chosen,
            on_pick: Rc::new(on_pick),
        }
    }
}

impl RenderOnce for Tiles {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let tiles = self.choices.into_iter().enumerate().map(|(index, tile)| {
            let chosen = index == self.chosen;
            let on_pick = Rc::clone(&self.on_pick);
            let (accent, hover) = (c.accent, c.control);
            Button::new((self.id, index))
                .accessibility_label(tile.label.clone())
                .selected(chosen)
                .size(px(28.))
                .flex_shrink_0()
                .rounded(px(7.))
                .border_1()
                .border_color(gpui_kit::transparent_black())
                .when(chosen, |this| {
                    this.bg(c.control).border_color(c.line_strong)
                })
                .focus_visible(move |style| style.border_color(accent))
                .hover(move |style| style.bg(hover))
                .tooltip(hint(tile.label))
                .on_click(move |_, window, cx| on_pick(index, window, cx))
                .child(tile.picture)
        });
        div().flex().flex_wrap().gap(px(3.)).children(tiles)
    }
}

//! Small square choices shown as pictures, such as the icons and colors of a server.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::icon::{hint, icon};
use crate::theme;

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ToggleHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The tile after the last one, which folds more choices out and in again.
struct Fold {
    id: &'static str,
    label: SharedString,
    open: bool,
    on_toggle: ToggleHandler,
}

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
    fold: Option<Fold>,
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
            fold: None,
        }
    }

    /// Ends the tiles with an arrow that shows more or fewer of them, as `open` says.
    #[must_use]
    pub fn fold(
        mut self,
        id: &'static str,
        label: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.fold = Some(Fold {
            id,
            label: label.into(),
            open,
            on_toggle: Box::new(on_toggle),
        });
        self
    }
}

/// An empty tile; what it shows and does is added by its user.
fn tile(id: impl Into<ElementId>, label: SharedString, cx: &App) -> Button {
    let c = &theme::current(cx).colors;
    let (accent, hover) = (c.accent, c.control);
    Button::new(id)
        .accessibility_label(label.clone())
        .size(px(28.))
        .flex_shrink_0()
        .rounded(px(7.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(accent))
        .hover(move |style| style.bg(hover))
        .tooltip(hint(label))
}

impl Fold {
    fn render(self, cx: &App) -> Button {
        let muted = theme::current(cx).colors.muted;
        let arrow = if self.open { "up" } else { "down" };
        tile(self.id, self.label, cx)
            .on_click(self.on_toggle)
            .child(icon(arrow, muted))
    }
}

impl RenderOnce for Tiles {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let tiles = self.choices.into_iter().enumerate().map(|(index, choice)| {
            let chosen = index == self.chosen;
            let on_pick = Rc::clone(&self.on_pick);
            tile((self.id, index), choice.label, cx)
                .selected(chosen)
                .when(chosen, |this| {
                    this.bg(c.control).border_color(c.line_strong)
                })
                .on_click(move |_, window, cx| on_pick(index, window, cx))
                .child(choice.picture)
        });
        let fold = self.fold.map(|fold| fold.render(cx));
        div()
            .flex()
            .flex_wrap()
            .gap(px(3.))
            .children(tiles)
            .children(fold)
    }
}

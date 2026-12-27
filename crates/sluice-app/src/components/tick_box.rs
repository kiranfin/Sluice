//! The little box that says whether something is picked.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, Styled as _, accesskit::Toggled, div,
    px, svg,
};

use crate::theme;

/// What a box stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    /// Not picked.
    Off,
    /// Picked.
    On,
    /// Some of what it stands for is picked.
    Partly,
}

impl Tick {
    /// The box of one thing.
    #[must_use]
    pub fn of(picked: bool) -> Self {
        if picked { Self::On } else { Self::Off }
    }

    /// How a screen reader says it.
    pub(super) fn toggled(self) -> Toggled {
        match self {
            Self::Off => Toggled::False,
            Self::On => Toggled::True,
            Self::Partly => Toggled::Mixed,
        }
    }

    /// The box over `all` things, of which `picked` are picked.
    #[must_use]
    pub fn over(picked: usize, all: usize) -> Self {
        match picked {
            0 => Self::Off,
            picked if picked == all => Self::On,
            _ => Self::Partly,
        }
    }
}

/// The box itself; whoever holds it takes the clicks. On a selected line an empty one
/// takes a stronger edge, without which it could not be made out there.
pub fn tick_box(tick: Tick, on_selection: bool, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let edge = if on_selection { c.muted } else { c.line_strong };
    let mark = div()
        .size(px(17.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .border_1();
    match tick {
        Tick::Off => mark.border_color(edge),
        Tick::On => mark.border_color(c.primary).bg(c.primary).child(
            svg()
                .path("icons/check.svg")
                .size(px(13.))
                .text_color(c.primary_ink),
        ),
        Tick::Partly => mark
            .border_color(c.primary)
            .bg(c.primary)
            .child(div().w(px(9.)).h(px(2.)).rounded(px(1.)).bg(c.primary_ink)),
    }
    .into_any_element()
}

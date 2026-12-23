//! The accent of one's own: picking it in the field opens the color wheel below.

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, IntoElement as _, Subscription, Window,
};
use sluice_core::Accent;

use super::{Open, SettingsDialog, options::AccentPick};
use crate::components::{ColorPicked, ColorWheel, accent_on_screen, form_row};

/// The color wheel on the look page.
pub(super) struct OwnAccent {
    wheel: Entity<ColorWheel>,
    _picked: Subscription,
}

impl OwnAccent {
    /// The wheel for `accent`, if that is a color of one's own.
    pub(super) fn of(
        accent: Accent,
        window: &mut Window,
        cx: &mut Context<SettingsDialog>,
    ) -> Option<Self> {
        let Accent::Custom(color) = accent else {
            return None;
        };
        let wheel = cx.new(|cx| ColorWheel::new(color, window, cx));
        let picked = cx.subscribe(&wheel, |this, _, picked: &ColorPicked, cx| {
            let accent = Accent::Custom(picked.0);
            // The pointer may still be dragging, so it is saved a little later.
            this.catalog.update(cx, |catalog, cx| {
                catalog.drag_settings(move |settings| settings.appearance.accent = accent, cx);
            });
        });
        Some(Self {
            wheel,
            _picked: picked,
        })
    }

    /// The wheel in the column of the fields.
    pub(super) fn row(&self) -> AnyElement {
        form_row("", self.wheel.clone().into_any_element())
    }
}

impl SettingsDialog {
    /// Takes the choice in the field for the accent.
    pub(super) fn pick_accent(
        &mut self,
        pick: AccentPick,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let accent = match pick {
            AccentPick::Neutral => Accent::Neutral,
            AccentPick::Blue => Accent::Blue,
            AccentPick::Peach => Accent::Peach,
            // It starts with the color that is on screen, so that nothing jumps.
            AccentPick::Own => Accent::Custom(accent_on_screen(cx)),
        };
        self.change(|settings| settings.appearance.accent = accent, cx);
        let wheel = OwnAccent::of(accent, window, cx);
        if let Some(Open::Settings { choices, .. }) = &mut self.open {
            choices.wheel = wheel;
        }
    }
}

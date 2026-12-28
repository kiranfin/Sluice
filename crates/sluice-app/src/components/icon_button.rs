//! A small button that is only an icon.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _, Styled, Window, base::Button,
    prelude::FluentBuilder as _, px,
};

use super::icon::{hint, icon};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An icon that can be clicked. `label` is its tooltip and its name for screen readers.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    enabled: bool,
    pressed: bool,
    /// Where Tab comes to it, among the others.
    place: isize,
    on_click: ClickHandler,
}

impl IconButton {
    /// `icon` is the name of a bundled icon, such as `close`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            enabled: true,
            pressed: false,
            place: 0,
            on_click: Box::new(on_click),
        }
    }

    /// A disabled button is dimmed and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// For a button such as the cross of a dialog, which is drawn first but should be the
    /// last that Tab comes to.
    #[must_use]
    pub(crate) fn last_in_tab_order(mut self) -> Self {
        self.place = 1;
        self
    }

    /// For a button that switches something: shows that it is on.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let (hover, accent) = (c.control, c.accent);
        let (color, lit) = if self.pressed {
            (accent, Some(Rgba { a: 0.2, ..accent }))
        } else {
            (c.muted, None)
        };
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(self.pressed)
            .tab_index(self.place)
            .disabled(!self.enabled)
            .when(!self.enabled, |this| this.opacity(0.4))
            .size(px(26.))
            .flex_shrink_0()
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .when_some(lit, Styled::bg)
            .hover(move |style| style.bg(lit.unwrap_or(hover)))
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(icon(self.icon, color))
    }
}

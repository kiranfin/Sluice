//! A small button that is only an icon.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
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
            on_click: Box::new(on_click),
        }
    }

    /// A disabled button is dimmed and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let (hover, accent) = (c.control, c.accent);
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .disabled(!self.enabled)
            .when(!self.enabled, |this| this.opacity(0.4))
            .size(px(26.))
            .flex_shrink_0()
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .hover(move |style| style.bg(hover))
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(icon(self.icon, c.muted))
    }
}

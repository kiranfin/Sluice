//! The one text button of Sluice.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled, Window, base::Button,
    prelude::FluentBuilder as _, px,
};

use crate::theme;

/// How much a button draws the eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action of a screen.
    Primary,
    /// Text only until hovered.
    Quiet,
    /// Quiet, but destructive.
    QuietDanger,
    /// Filled, without competing with the main action.
    Subtle,
    /// The main action, when it destroys something.
    Danger,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A labelled button.
#[derive(IntoElement)]
pub struct ActionButton {
    id: ElementId,
    label: SharedString,
    kind: ButtonKind,
    held: bool,
    enabled: bool,
    on_click: Option<ClickHandler>,
}

impl ActionButton {
    /// A button that does nothing until [`Self::on_click`] is set.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: ButtonKind) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            held: false,
            enabled: true,
            on_click: None,
        }
    }

    /// Keeps a toggle button filled while what it toggles is open.
    #[must_use]
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// A disabled button is dimmed and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called on click, Enter or Space.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let (background, text) = match self.kind {
            ButtonKind::Primary => (Some(c.primary), c.primary_ink),
            ButtonKind::Quiet => (self.held.then_some(c.nav_selected), c.text),
            ButtonKind::QuietDanger => (None, c.bad),
            ButtonKind::Subtle => (Some(c.raised), c.text),
            ButtonKind::Danger => (Some(c.bad), c.panel),
        };
        let primary = matches!(self.kind, ButtonKind::Primary | ButtonKind::Danger);
        let (hover, accent) = (c.raised, c.accent);

        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .h(px(44.))
            .px(px(16.))
            .flex_shrink_0()
            .rounded(px(12.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .disabled(!self.enabled)
            .map(|this| {
                if self.enabled {
                    this.cursor_pointer()
                } else {
                    this.opacity(0.45)
                }
            })
            .text_color(text)
            .font_weight(if primary {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .when_some(background, Styled::bg)
            .map(|this| {
                if primary && self.enabled {
                    this.hover(|style| style.opacity(0.9))
                } else if self.enabled {
                    this.hover(move |style| style.bg(hover))
                } else {
                    this
                }
            })
            .when_some(self.on_click, Button::on_click)
            .child(self.label)
    }
}

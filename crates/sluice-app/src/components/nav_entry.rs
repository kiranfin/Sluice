//! One line of the navigation on the left.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A server or page in the navigation.
#[derive(IntoElement)]
pub struct NavEntry {
    id: ElementId,
    label: SharedString,
    current: bool,
    quiet: bool,
    connected: bool,
    leading: Option<AnyElement>,
    on_click: ClickHandler,
}

impl NavEntry {
    /// An entry that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            current: false,
            quiet: false,
            connected: false,
            leading: None,
            on_click: Box::new(on_click),
        }
    }

    /// Marks the entry of the page on screen.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Muted text, for entries that are not servers.
    #[must_use]
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Shows the green dot of a live connection.
    #[must_use]
    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }

    /// Something in front of the label, such as an avatar.
    #[must_use]
    pub fn leading(mut self, leading: AnyElement) -> Self {
        self.leading = Some(leading);
        self
    }
}

impl RenderOnce for NavEntry {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(self.current)
            .w_full()
            .h(px(48.))
            .flex_shrink_0()
            .justify_start()
            .gap(px(11.))
            .px(px(10.))
            .rounded(px(12.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .cursor_pointer()
            .when(self.quiet, |this| this.text_color(c.muted))
            .map(|this| {
                if self.current {
                    this.bg(c.nav_selected).font_weight(FontWeight::MEDIUM)
                } else {
                    this.hover(move |style| style.bg(c.raised))
                }
            })
            .on_click(self.on_click)
            .children(self.leading)
            .child(div().truncate().child(self.label))
            .when(self.connected, |this| {
                this.child(
                    div()
                        .ml_auto()
                        .flex_shrink_0()
                        .size(px(8.))
                        .rounded(px(8.))
                        .bg(c.ok),
                )
            })
    }
}

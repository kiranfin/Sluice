//! One server in the list on the left.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An icon and a name, with a dot for a live connection.
#[derive(IntoElement)]
pub struct NavEntry {
    id: ElementId,
    icon: Svg,
    label: SharedString,
    current: bool,
    connected: bool,
    on_click: ClickHandler,
}

impl NavEntry {
    /// An entry that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: Svg,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            current: false,
            connected: false,
            on_click: Box::new(on_click),
        }
    }

    /// Marks the entry on screen.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Shows the green dot of a live connection.
    #[must_use]
    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }
}

/// The dot that stands for a connection.
pub fn connection_dot(live: bool, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    div()
        .flex_shrink_0()
        .size(px(7.))
        .rounded(px(7.))
        .bg(if live { c.ok } else { c.line_strong })
}

impl RenderOnce for NavEntry {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let dot = self.connected.then(|| connection_dot(true, cx));
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(self.current)
            .w_full()
            .h(px(30.))
            .flex_shrink_0()
            .justify_start()
            .gap(px(9.))
            .px(px(9.))
            .rounded(px(8.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .when(self.current, |this| {
                this.bg(c.control).font_weight(FontWeight::MEDIUM)
            })
            .on_click(self.on_click)
            .child(self.icon)
            .child(div().flex_1().min_w_0().truncate().child(self.label))
            .children(dot)
    }
}

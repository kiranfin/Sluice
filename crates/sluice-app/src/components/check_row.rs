//! A whole line that ticks and clears a box.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::Button, div, px, svg,
};

use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A box with a title and an optional second line.
#[derive(IntoElement)]
pub struct CheckRow {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    side: Option<SharedString>,
    checked: bool,
    on_click: ClickHandler,
}

impl CheckRow {
    /// `on_click` should flip the value behind `checked`.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        checked: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            side: None,
            checked,
            on_click: Box::new(on_click),
        }
    }

    /// A second, quieter line below the title.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// A quiet note at the right end.
    #[must_use]
    pub fn side(mut self, side: impl Into<SharedString>) -> Self {
        self.side = Some(side.into());
        self
    }
}

impl RenderOnce for CheckRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let mark = div()
            .size(px(17.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .border_1()
            .border_color(if self.checked {
                c.primary
            } else {
                c.line_strong
            });
        let mark = if self.checked {
            mark.bg(c.primary).child(
                svg()
                    .path("icons/check.svg")
                    .size(px(13.))
                    .text_color(c.primary_ink),
            )
        } else {
            mark
        };
        let text = div()
            .flex_1()
            .min_w_0()
            .child(div().truncate().child(self.title.clone()))
            .children(
                self.detail
                    .map(|detail| div().truncate().text_color(c.muted).child(detail)),
            );
        Button::new(self.id)
            .accessibility_label(self.title)
            .selected(self.checked)
            .w_full()
            .min_h(px(28.))
            .py(px(4.))
            .px(px(6.))
            .justify_start()
            .gap(px(9.))
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(c.text)
            .hover(move |style| style.bg(c.control))
            .line_height(px(18.))
            .on_click(self.on_click)
            .child(mark)
            .child(text)
            .children(
                self.side
                    .map(|side| div().flex_shrink_0().text_color(c.muted).child(side)),
            )
    }
}

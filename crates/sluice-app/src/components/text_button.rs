//! A quiet word that can be clicked, for lines that mostly inform.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
    px,
};

use super::icon::hint;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Looks like the text around it until the pointer is on it. `label` is its tooltip and says
/// what a click does.
#[derive(IntoElement)]
pub struct TextButton {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    on_click: ClickHandler,
}

impl TextButton {
    /// A button that shows `text`.
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            label: label.into(),
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for TextButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let (hover, text, accent) = (c.control, c.text, c.accent);
        // What it shows and what a click does, so that neither is lost on a screen reader.
        let name = format!("{}, {}", self.text, self.label);
        Button::new(self.id)
            .accessibility_label(name)
            .h(px(28.))
            .px(px(8.))
            .flex_shrink_0()
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .text_size(px(12.))
            .text_color(c.muted)
            .hover(move |style| style.bg(hover).text_color(text))
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(self.text)
    }
}

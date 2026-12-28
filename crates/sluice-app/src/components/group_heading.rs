//! The heading that folds what is below it, such as a group of servers or the advanced part
//! of a form, and the line that parts groups where there is no room for a heading.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
    div, px,
};

use super::icon::icon;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A chevron and the name of what it folds.
#[derive(IntoElement)]
pub struct GroupHeading {
    id: ElementId,
    label: SharedString,
    folded: bool,
    on_click: ClickHandler,
}

impl GroupHeading {
    /// A heading that calls `on_click` to fold or unfold.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        folded: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            folded,
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for GroupHeading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let chevron = if self.folded { "fold" } else { "down" };
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .aria_expanded(!self.folded)
            .w_full()
            .h(px(28.))
            .flex_shrink_0()
            .justify_start()
            .gap(px(5.))
            .mt(px(6.))
            .pl(px(6.))
            .pr(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .text_size(px(12.))
            .text_color(c.muted)
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .on_click(self.on_click)
            .child(icon(chevron, c.muted).size(px(13.)))
            .child(div().flex_1().min_w_0().truncate().child(self.label))
    }
}

/// A short line between two groups in the narrow server list.
pub fn group_divider(cx: &App) -> impl IntoElement + use<> {
    let line = theme::current(cx).colors.line;
    div()
        .flex_shrink_0()
        .mx(px(6.))
        .my(px(4.))
        .h(px(1.))
        .bg(line)
}

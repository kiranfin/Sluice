//! The area below the file lists: tabs that choose what it shows, tools on the right.

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::file_name::shown;
use crate::theme;

type PickHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// One tab of the lower area.
pub struct DockTab {
    id: &'static str,
    label: SharedString,
    selected: bool,
    on_pick: PickHandler,
}

impl DockTab {
    /// `id` names it for tests and scripts.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        selected: bool,
        on_pick: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: shown(label.into()),
            selected,
            on_pick: Box::new(on_pick),
        }
    }

    fn render(self, cx: &App) -> AnyElement {
        let c = &theme::current(cx).colors;
        let (hover, accent, selected) = (c.control, c.accent, self.selected);
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(selected)
            .h(px(28.))
            .px(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if selected { c.text } else { c.muted })
            .map(|this| {
                if selected {
                    this.bg(c.control_hover)
                } else {
                    this.hover(move |style| style.bg(hover))
                }
            })
            .on_click(move |_, window, cx| (self.on_pick)(window, cx))
            .child(self.label)
            .into_any_element()
    }
}

/// The panel with `tabs` in its first line, `lead` after them, `tools` at the right end of it
/// and `body` below, which gets all the room that is left.
pub fn dock(
    tabs: Vec<DockTab>,
    lead: Vec<AnyElement>,
    tools: Vec<AnyElement>,
    body: AnyElement,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let heading = div()
        .h(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(3.))
        .px(px(9.))
        .children(tabs.into_iter().map(|tab| tab.render(cx)))
        .children(lead)
        .child(div().flex_1())
        .children(tools);
    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(11.))
        .bg(c.panel)
        .child(heading)
        .child(div().flex_1().min_h_0().child(body))
        .into_any_element()
}

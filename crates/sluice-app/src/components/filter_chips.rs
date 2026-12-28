//! Buttons that narrow a list to one kind of line, each saying how many there are.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use crate::theme;

/// One choice of the filter.
pub struct FilterChip {
    /// What the choice is called.
    pub label: &'static str,
    /// How many lines it shows; a choice without any cannot be picked.
    pub count: usize,
}

/// `chips` in a row, `selected` highlighted. `on_pick` receives the place of the clicked one.
pub fn filter_chips(
    id: &'static str,
    chips: Vec<FilterChip>,
    selected: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let on_pick = Rc::new(on_pick);
    let buttons = chips.into_iter().enumerate().map(|(index, chip)| {
        let chosen = index == selected;
        let on_pick = Rc::clone(&on_pick);
        let count: SharedString = chip.count.to_string().into();
        let (accent, hover) = (c.accent, c.control);
        Button::new((id, index))
            .accessibility_label(format!("{} {count}", chip.label))
            .selected(chosen)
            .disabled(chip.count == 0)
            .when(chip.count == 0, |this| this.opacity(0.5))
            .h(px(28.))
            .px(px(11.))
            .gap(px(7.))
            .rounded(px(8.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if chosen { c.text } else { c.muted })
            .map(|this| {
                if chosen {
                    this.bg(c.control_hover)
                } else {
                    this.hover(move |style| style.bg(hover))
                }
            })
            .on_click(move |_, window, cx| on_pick(index, window, cx))
            .child(chip.label)
            .child(
                div()
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(12.))
                    .child(count),
            )
    });
    div()
        .flex()
        .flex_wrap()
        .flex_shrink_0()
        .gap(px(2.))
        .px(px(8.))
        .py(px(6.))
        .children(buttons)
        .into_any_element()
}

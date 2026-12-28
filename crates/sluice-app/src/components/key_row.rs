//! One line of the list of shortcuts: what it does and the keys, which a click changes.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Styled as _, Window,
    base::{Button, TestSupportExt as _},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme;

/// What stands on the right of a line.
pub enum KeyState {
    /// These keys, which can be changed.
    Set(SharedString),
    /// No keys yet; `0` says so.
    Unset(SharedString),
    /// Waiting for the keys to be pressed; `0` asks for them.
    Listening(SharedString),
    /// Keys that stay as they are.
    Fixed(SharedString),
}

/// What stands above a group of lines.
pub fn key_heading(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .flex_shrink_0()
        .pt(px(6.))
        .pb(px(2.))
        .text_size(px(12.))
        .text_color(theme::current(cx).colors.muted)
        .child(text.into())
        .into_any_element()
}

/// A line that calls `on_click` when its keys are clicked. Fixed keys cannot be.
pub fn key_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    state: KeyState,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let label: SharedString = label.into();
    let keys = match state {
        KeyState::Fixed(text) => div()
            .id(id)
            .test_support()
            .px(px(8.))
            .text_color(c.muted)
            .child(text)
            .into_any_element(),
        state => {
            let (text, color, listening) = match state {
                KeyState::Set(text) => (text, c.text, false),
                KeyState::Listening(text) => (text, c.accent, true),
                KeyState::Unset(text) | KeyState::Fixed(text) => (text, c.muted, false),
            };
            Button::new(id)
                .accessibility_label(format!("{label}: {text}"))
                .h(px(22.))
                .px(px(8.))
                .rounded(px(6.))
                .border_1()
                .border_color(gpui_kit::transparent_black())
                .focus_visible(move |style| style.border_color(c.accent))
                .when(listening, |this| this.border_color(c.accent))
                .bg(c.control)
                .text_color(color)
                .hover(move |style| style.bg(c.control_hover))
                .on_click(on_click)
                .child(text)
                .into_any_element()
        }
    };
    div()
        .h(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(div().min_w_0().truncate().child(label))
        .child(div().flex_shrink_0().child(keys))
        .into_any_element()
}

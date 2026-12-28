//! The field above a list that narrows it to what is typed.

use super::text_menu::field_menu;
use gpui_kit::{
    AnyElement, App, Entity, Focusable as _, InteractiveElement as _, IntoElement as _,
    MouseButton, ParentElement as _, SharedString, Styled as _, Window, base::TestSupportExt as _,
    component::input::Input, div, px,
};

use super::{FieldState, IconButton, icon::icon};
use crate::theme;

/// The field with what it found behind it and the button that closes it, which `close` is.
pub fn filter_bar(
    id: &'static str,
    state: &Entity<FieldState>,
    hits: Option<SharedString>,
    close: IconButton,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let focused = state.focus_handle(cx).is_focused(window);
    let field = div()
        .id(id)
        .test_support()
        .flex_1()
        .min_w_0()
        .h(px(28.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(if focused { c.accent } else { c.line })
        .bg(c.bg)
        // A right click in the field is not one in the list below it.
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .child(
            Input::new(state)
                .context_menu(field_menu(state))
                .appearance(false)
                .text_size(px(13.)),
        );
    let hits = div()
        .min_w(px(76.))
        .flex()
        .justify_end()
        .flex_shrink_0()
        .text_size(px(12.))
        .children(hits);
    div()
        .h(px(38.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(8.))
        .pr(px(3.))
        .pb(px(6.))
        .text_color(c.muted)
        .child(icon("find", c.muted))
        .child(field)
        .child(hits)
        .child(close)
        .into_any_element()
}

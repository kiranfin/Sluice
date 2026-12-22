//! A question that has to be answered before anything else.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FocusHandle, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, Styled as _, Window, div, px,
};

use super::floating;
use crate::theme;

/// A card over the dimmed window with `body` and `buttons`. Escape calls `on_cancel`, which
/// needs the keyboard to be inside the dialog: the caller focuses `focus` when it opens it.
pub fn dialog(
    title: impl Into<SharedString>,
    body: Vec<AnyElement>,
    buttons: Vec<AnyElement>,
    focus: &FocusHandle,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let shade = theme::current(cx).colors.shadow;
    let on_cancel = Rc::new(on_cancel);
    let card = floating(cx)
        .w(px(460.))
        .max_h_full()
        .p(px(26.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .text_size(px(19.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.into()),
        )
        .children(body)
        .child(div().flex().justify_end().gap(px(8.)).children(buttons));
    div()
        .id("dialog")
        .track_focus(focus)
        .absolute()
        .inset_0()
        .p(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .bg(shade)
        .occlude()
        .capture_key_down(move |event, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                on_cancel(window, cx);
            }
        })
        .child(card)
        .into_any_element()
}

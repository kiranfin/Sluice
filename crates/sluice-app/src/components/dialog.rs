//! A question that has to be answered before anything else.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FocusHandle, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, Styled as _, Window, div, px,
};

use super::{IconButton, floating};
use crate::{strings, theme};

type CancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A card over the dimmed window with `body` and `buttons`. Escape and the cross call
/// `on_cancel`. Escape needs the keyboard to be inside the dialog: the caller focuses `focus`
/// when it opens it.
pub fn dialog(
    title: impl Into<SharedString>,
    body: Vec<AnyElement>,
    buttons: Vec<AnyElement>,
    focus: &FocusHandle,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let shade = theme::current(cx).colors.shadow;
    let on_cancel: CancelHandler = Rc::new(on_cancel);
    let heading = heading(title.into(), Rc::clone(&on_cancel));
    let card = floating(cx)
        .w(px(430.))
        .max_h_full()
        .px(px(20.))
        .pt(px(14.))
        .pb(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading)
        .children(body)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .pt(px(6.))
                .children(buttons),
        );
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

fn heading(title: SharedString, on_close: CancelHandler) -> AnyElement {
    let close = IconButton::new(
        "dialog-close",
        "close",
        strings::CLOSE,
        move |_, window, cx| on_close(window, cx),
    );
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.))
        .mr(px(-8.))
        .child(
            div()
                .min_w_0()
                .pt(px(3.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(close)
        .into_any_element()
}

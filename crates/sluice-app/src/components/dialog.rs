//! A question or a task that has to be finished before anything else.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div, px,
};

use super::{ActionButton, IconButton, floating, live_chip};
use crate::{strings, theme};

/// Wide enough for a short question.
const WIDTH: f32 = 430.;

type CancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A card over the dimmed window. Title and buttons stay in place while the body scrolls,
/// Tab does not leave it, and Escape and the cross cancel.
#[derive(IntoElement)]
pub struct Dialog {
    title: SharedString,
    live: bool,
    focus: FocusHandle,
    width: Pixels,
    body: Vec<AnyElement>,
    buttons: Vec<ActionButton>,
    on_cancel: CancelHandler,
}

impl Dialog {
    /// Escape and Tab need the keyboard to be inside: the caller focuses `focus` when it opens
    /// the dialog. Every dialog on screen needs a handle of its own.
    pub fn new(
        title: impl Into<SharedString>,
        focus: &FocusHandle,
        on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            live: false,
            focus: focus.clone(),
            width: px(WIDTH),
            body: Vec::new(),
            buttons: Vec::new(),
            on_cancel: Rc::new(on_cancel),
        }
    }

    /// For content that needs more room than a question.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = px(width);
        self
    }

    /// Says in the header that the question is about a live server.
    #[must_use]
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// Adds a block below the ones before.
    #[must_use]
    pub fn child(mut self, block: impl IntoElement) -> Self {
        self.body.push(block.into_any_element());
        self
    }

    /// The buttons at the bottom right, the main one first.
    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = ActionButton>) -> Self {
        self.buttons.extend(buttons);
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let veil = theme::current(cx).colors.veil;
        let body = div()
            .id("dialog-body")
            .min_h_0()
            .overflow_y_scroll()
            .px(px(20.))
            .pt(px(4.))
            .pb(px(10.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(self.body);
        let footer = div()
            .flex_shrink_0()
            .flex()
            .justify_end()
            .gap(px(8.))
            .px(px(20.))
            .pt(px(12.))
            .pb(px(18.))
            .children(self.buttons);
        let card = floating(cx)
            .w(self.width)
            .max_h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(heading(
                self.title,
                self.live,
                Rc::clone(&self.on_cancel),
                cx,
            ))
            .child(body)
            .child(footer);
        let on_cancel = self.on_cancel;
        div()
            .absolute()
            .inset_0()
            .p(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .bg(veil)
            .occlude()
            .capture_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    on_cancel(window, cx);
                }
            })
            .child(card)
            .focus_trap(ElementId::from(&self.focus), &self.focus)
    }
}

/// The title, with the chip of a live server, and the cross.
fn heading(title: SharedString, live: bool, on_close: CancelHandler, cx: &App) -> AnyElement {
    let close = IconButton::new(
        "dialog-close",
        "close",
        strings::CLOSE,
        move |_, window, cx| on_close(window, cx),
    );
    div()
        .h(px(48.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .pl(px(20.))
        .pr(px(10.))
        .child(named(title, live, cx))
        .child(close)
        .into_any_element()
}

fn named(title: SharedString, live: bool, cx: &App) -> Div {
    let read = if live {
        strings::live_name(&title).into()
    } else {
        title.clone()
    };
    let title = div()
        .id("dialog-title")
        .test_support()
        .role(Role::Heading)
        .aria_label(read)
        .min_w_0()
        .truncate()
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(8.))
        .child(title)
        .children(live.then(|| live_chip("dialog-live", cx)))
}

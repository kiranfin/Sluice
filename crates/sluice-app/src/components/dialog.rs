//! A question or a task that has to be finished before anything else.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div, px,
};

use super::Scrolled;
use super::{ActionButton, IconButton, file_name::shown, floating, live_chip};
use crate::{strings, theme};

/// Wide enough for a short question.
const WIDTH: f32 = 430.;

type CancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a dialog keeps while it is on screen.
struct Parts {
    /// Around the body, to tell a field in it from a button below.
    body: FocusHandle,
    /// The last button, which is the one that does no harm.
    safe: FocusHandle,
    /// The title of the dialog that has had its keyboard moved to where it starts.
    started: Option<SharedString>,
}

/// A card over the dimmed window. Title and buttons stay in place while the body scrolls.
/// The keyboard starts in the first field, or on the last button if there is none, Tab does
/// not leave it, and Escape and the cross cancel.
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
            title: shown(title.into()),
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

    /// The buttons at the bottom right: the main one first, and the one that does no harm
    /// last.
    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = ActionButton>) -> Self {
        self.buttons.extend(buttons);
        self
    }
}

/// The caller gives the keyboard to the dialog as a whole; from there it goes on to where
/// the dialog starts. Only once, so that a click beside the fields does not move it again.
fn start(
    parts: &Entity<Parts>,
    dialog: &FocusHandle,
    title: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    if !dialog.is_focused(window) || parts.read(cx).started.as_ref() == Some(title) {
        return;
    }
    let (parts, dialog, title) = (parts.clone(), dialog.clone(), title.clone());
    // After this frame, which knows what Tab can stop at.
    window.defer(cx, move |window, cx| {
        if !dialog.is_focused(window) {
            return;
        }
        window.focus_next(cx);
        let (body, safe) = parts.update(cx, |parts, _| {
            parts.started = Some(title);
            (parts.body.clone(), parts.safe.clone())
        });
        if !body.contains_focused(window, cx) {
            safe.focus(window, cx);
        }
    });
}

impl Dialog {
    /// Moves the keyboard to where the dialog starts. Returns what holds its body.
    fn keyboard(&mut self, window: &mut Window, cx: &mut App) -> FocusHandle {
        let key = ElementId::NamedChild(Arc::new(ElementId::from(&self.focus)), "parts".into());
        let parts = window.use_keyed_state(key, cx, |_, cx| Parts {
            body: cx.focus_handle(),
            safe: cx.focus_handle().tab_stop(true),
            started: None,
        });
        start(&parts, &self.focus, &self.title, window, cx);
        if let Some(last) = self.buttons.pop() {
            self.buttons.push(last.track_focus(&parts.read(cx).safe));
        }
        parts.read(cx).body.clone()
    }
}

impl RenderOnce for Dialog {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = self.keyboard(window, cx);
        let veil = theme::current(cx).colors.veil;
        let column = div()
            .track_focus(&held)
            .px(px(20.))
            .pt(px(4.))
            .pb(px(10.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(self.body);
        let body = Scrolled::column("dialog-body", column).min_h_0();
        let footer = div()
            .flex_shrink_0()
            .flex()
            .justify_end()
            .gap(px(8.))
            .px(px(20.))
            .pt(px(12.))
            .pb(px(18.))
            .children(self.buttons);
        // To a screen reader the card is a dialog of this name, which holds the rest back.
        let key = ElementId::NamedChild(Arc::new(ElementId::from(&self.focus)), "card".into());
        let card = floating(cx)
            .id(key)
            .role(Role::Dialog)
            .aria_label(spoken_title(&self.title, self.live))
            .a11y_synthetic_children(|card| card.parent_node().set_modal())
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
    )
    .last_in_tab_order();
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

/// The title as it is read, which says when the server is a live one.
fn spoken_title(title: &SharedString, live: bool) -> SharedString {
    if live {
        strings::live_name(title).into()
    } else {
        title.clone()
    }
}

fn named(title: SharedString, live: bool, cx: &App) -> Div {
    let read = spoken_title(&title, live);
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

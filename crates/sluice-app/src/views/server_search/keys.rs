//! Moving through the hits with the keyboard. Escape is left to the frame.

use gpui_kit::{Context, FocusHandle, Focusable as _, KeyDownEvent, ScrollStrategy, Window};

use super::ServerSearchView;

impl ServerSearchView {
    /// Where the keyboard belongs: on the hits once there are some, else in the field.
    pub(super) fn keyboard_home(&self, cx: &Context<Self>) -> FocusHandle {
        if self.current.is_some() {
            self.list_focus.clone()
        } else {
            self.field.read(cx).focus_handle(cx)
        }
    }

    pub(super) fn take_keyboard_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown {
            self.keyboard_home(cx).focus(window, cx);
        }
    }

    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let listed = self.list_focus.is_focused(window);
        match key {
            "down" | "up" if !self.found.is_empty() => {
                // From the field, the arrow down leads to the first hit.
                if !listed && key == "up" {
                    return;
                }
                let from = self.current.filter(|_| listed);
                self.current = self.found.step(from, key == "down");
                self.list_focus.focus(window, cx);
                if let Some(row) = self.current {
                    self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
                }
                cx.notify();
            }
            "enter" if listed => {
                if let Some(row) = self.current {
                    self.pick(row, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

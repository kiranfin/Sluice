//! Moving through the list and ticking with the keyboard.

use gpui_kit::{Context, KeyDownEvent, Window};

use super::{CompareView, Stage};
use crate::model::Review;

impl CompareView {
    fn move_to(&mut self, index: usize, cx: &mut Context<Self>) {
        let count = self.review().map_or(0, Review::len);
        self.current = index.min(count.saturating_sub(1));
        self.scroll
            .scroll_to_item(self.current, gpui_kit::ScrollStrategy::Nearest);
        cx.notify();
    }

    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "f5" && !matches!(self.stage, Stage::Running(_)) {
            cx.stop_propagation();
            self.start(window, cx);
            return;
        }
        // The other keys move through the list; buttons keep their own.
        if !self.list_focus.is_focused(window) {
            return;
        }
        match event.keystroke.key.as_str() {
            "up" => self.move_to(self.current.saturating_sub(1), cx),
            "down" => self.move_to(self.current + 1, cx),
            "space" => self.toggle(self.current, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

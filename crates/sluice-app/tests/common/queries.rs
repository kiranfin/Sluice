//! What a test can ask about the window.

use gpui_kit::{ElementId, Pixels, test::TestWindowExt as _};

use super::App;

impl App<'_> {
    /// Whether a tool is there and can be clicked.
    pub fn offers(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| {
            window
                .try_find(id)
                .is_some_and(|tool| tool.disabled() != Some(true))
        })
    }

    /// How much of the window is left of the element's right edge.
    pub fn room_right_of(&mut self, id: impl Into<ElementId>) -> Pixels {
        self.cx.update(|window, _| {
            let edge = window.find(id).bounds().right();
            window.viewport_size().width - edge
        })
    }

    /// How many numbered elements of a kind there are, counted from the first.
    pub fn count(&mut self, id: &'static str) -> usize {
        (0_usize..100)
            .take_while(|&index| self.has((id, index)))
            .count()
    }

    /// Whether the dialog that asks for a secret is open.
    pub fn asks_for_secret(&mut self) -> bool {
        self.has("dialog-confirm")
    }

    /// Whether the keyboard is on the element.
    pub fn has_keyboard(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| {
            let found = window.try_find(id);
            found.is_some_and(|element| element.try_focused() == Ok(Some(true)))
        })
    }

    pub fn has(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

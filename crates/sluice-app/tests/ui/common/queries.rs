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

    /// Whether the middle of the element is inside what the server form shows of itself.
    pub fn in_form_view(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| {
            let form = window.find("server-form").bounds();
            window
                .try_find(id)
                .is_some_and(|element| form.contains(&element.bounds().center()))
        })
    }

    /// The same for a field, which is only known by what is typed into.
    pub fn field_in_form_view(&mut self, field: &'static str) -> bool {
        self.cx.update(|window, _| {
            let form = window.find("server-form").bounds();
            window
                .within(field)
                .try_find("input-state")
                .is_some_and(|input| form.contains(&input.bounds().center()))
        })
    }

    /// Which of `labels` the open right click menu of a server holds, on its first level
    /// and below "Erweitert", which this unfolds.
    pub fn menu_offers<const N: usize>(&mut self, labels: [&str; N]) -> [bool; N] {
        let found = |app: &mut Self, menu: &'static str| {
            app.cx.update(|window, _| {
                let menu = window.within(menu);
                labels.map(|label| menu.try_find_by_label(label).is_some())
            })
        };
        let first = found(self, "popup-menu");
        self.choose("Erweitert");
        let below = found(self, "submenu");
        std::array::from_fn(|index| first[index] || below[index])
    }

    /// How many numbered elements of a kind there are, counted from the first.
    pub fn count(&mut self, id: &'static str) -> usize {
        (0_usize..100)
            .take_while(|&index| self.has((id, index)))
            .count()
    }

    /// The value the app saved for `pointer` in `settings.json`.
    pub fn saved_setting(world: &super::World, pointer: &str) -> serde_json::Value {
        let settings: serde_json::Value =
            serde_json::from_str(&world.saved("settings.json")).unwrap_or_default();
        settings.pointer(pointer).cloned().unwrap_or_default()
    }

    /// Where the element begins from the top.
    pub fn top(&mut self, id: impl Into<ElementId>) -> Pixels {
        self.cx.update(|window, _| window.find(id).bounds().top())
    }

    /// How tall the element is.
    pub fn height(&mut self, id: impl Into<ElementId>) -> Pixels {
        self.cx
            .update(|window, _| window.find(id).bounds().size.height)
    }

    /// How wide the element is.
    pub fn width(&mut self, id: impl Into<ElementId>) -> Pixels {
        self.cx
            .update(|window, _| window.find(id).bounds().size.width)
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

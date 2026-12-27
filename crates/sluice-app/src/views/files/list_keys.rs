//! What the keys do in a file list: moving, selecting, opening and its menu. What the
//! files can have done to them is in the commands.

use gpui_kit::{Context, KeyDownEvent, Keystroke, Point, Window, point, px};
use sluice_core::{EntryKind, Way};

use super::{column::ColumnView, command::Command, side::Request};
use crate::{
    model::{Column, Pick, TO_THE_END},
    theme,
};

/// Where the menu of a row opens, from the left edge of its list.
const MENU_INSET: f32 = 40.;

/// What a key writes, if that is meant for finding a name. Space keeps selecting the row it
/// is on, and with Ctrl or Alt a key is a shortcut.
fn written(stroke: &Keystroke) -> Option<&str> {
    let held = stroke.modifiers;
    if held.control || held.alt || held.platform {
        return None;
    }
    let blank = |character: char| character.is_whitespace() || character.is_control();
    stroke
        .key_char
        .as_deref()
        .filter(|text| !text.is_empty() && !text.contains(blank))
}

/// Alt with an arrow goes along the folders that were shown.
fn along(stroke: &Keystroke) -> Option<Way> {
    let held = stroke.modifiers;
    if !held.alt || held.control || held.shift || held.platform {
        return None;
    }
    match stroke.key.as_str() {
        "left" => Some(Way::Back),
        "right" => Some(Way::Forward),
        _ => None,
    }
}

/// Whether the key asks for a context menu.
fn asks_for_menu(stroke: &Keystroke) -> bool {
    stroke.key == "menu" || (stroke.key == "f10" && stroke.modifiers.shift)
}

impl ColumnView {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Keys that reach this far while a name or path is typed belong to the field.
        // Stopping them here would keep the letters from arriving in it.
        if self.is_typing(window, cx) {
            return;
        }
        let stroke = &event.keystroke;
        // Buttons above the list press themselves with Enter and Space.
        let here = self.focus.is_focused(window);
        // Before the type-ahead, which a named key must never reach.
        if here && asks_for_menu(stroke) {
            return self.menu_at_cursor(cx);
        }
        if let Some(text) = written(stroke) {
            return self.jump_to(text, window, cx);
        }
        // Fixed keys, because the keys that can be chosen know no Alt.
        if let Some(way) = along(stroke) {
            return self.travel(way, cx);
        }
        // A key the user gave to a command is that command's.
        if Command::ALL.into_iter().any(|one| one.takes(stroke, cx)) {
            return;
        }
        match stroke.key.as_str() {
            "backspace" => self.model.update(cx, Column::up),
            "enter" if here => self.open_selected(cx),
            "space" if here => self.toggle_cursor(cx),
            _ => self.move_cursor(stroke, cx),
        }
    }

    /// How many rows a page of the list has.
    fn page(&self, cx: &Context<Self>) -> isize {
        let scroll = &self.model.read(cx).scroll;
        let height = scroll.0.borrow().base_handle.bounds().size.height;
        let row = theme::current(cx).appearance.density.row_height();
        // Whole rows, one of which stays in sight.
        #[allow(clippy::cast_possible_truncation)]
        let rows = (f32::from(height) / f32::from(row)).floor() as isize;
        (rows - 1).max(1)
    }

    fn move_cursor(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) {
        let by = match stroke.key.as_str() {
            "down" => 1,
            "up" => -1,
            "pagedown" => self.page(cx),
            "pageup" => -self.page(cx),
            "end" => TO_THE_END,
            "home" => -TO_THE_END,
            _ => return,
        };
        // As in the Explorer: Shift takes everything along, Ctrl selects nothing new.
        let held = stroke.modifiers;
        let how = match (held.shift, held.control) {
            (true, _) => Some(Pick::Range),
            (false, true) => None,
            (false, false) => Some(Pick::Only),
        };
        self.model.update(cx, |column, cx| {
            column.step(by, how, cx);
            cx.notify();
        });
    }

    /// Enter opens a folder, and every selected file in the editor.
    fn open_selected(&mut self, cx: &mut Context<Self>) {
        let selection = self.model.read(cx).selection();
        let files = selection.iter().all(|one| one.kind == EntryKind::File);
        if files && !selection.is_empty() {
            return cx.emit(Request::Edit);
        }
        if let [entry] = selection.as_slice() {
            self.model
                .update(cx, |column, cx| column.enter(&entry.name, cx));
        }
    }

    fn toggle_cursor(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |column, cx| {
            if let Some(name) = column.cursor().map(str::to_owned) {
                column.pick(&name, Pick::Toggle, cx);
            }
        });
    }

    /// The menu of the row the keys are on, or else of the folder, where that row is.
    fn menu_at_cursor(&mut self, cx: &mut Context<Self>) {
        let column = self.model.read(cx);
        let cursor = column.cursor_position();
        let name = cursor.and_then(|index| column.shown().get(index).map(|one| one.name.clone()));
        let handle = column.scroll.0.borrow().base_handle.clone();
        let list = handle.bounds();
        let row = theme::current(cx).appearance.density.row_height();
        // Below the row, but not outside the list if that row is scrolled away.
        let below = cursor.map_or(0, |index| index + usize::from(self.adds_folder()) + 1);
        #[allow(clippy::cast_precision_loss)]
        let below = handle.offset().y + px(below as f32 * f32::from(row));
        let y = (list.top() + below).clamp(list.top(), list.bottom());
        let position: Point<_> = point(list.left() + px(MENU_INSET), y);
        match name {
            Some(name) => self.row_menu(&name, position, cx),
            None => cx.emit(Request::Menu(position)),
        }
    }

    /// Goes to the name that starts with what has been typed. The column takes the keyboard
    /// from whatever in it had it, so that Enter opens what was jumped to.
    fn jump_to(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let ahead = &mut self.ahead;
        let found = self
            .model
            .update(cx, |column, cx| column.jump(ahead, text, now, cx));
        if found {
            self.focus.focus(window, cx);
        }
    }

    /// The row the keys are on, while they are being used.
    pub(super) fn ringed(&self, window: &Window, cx: &Context<Self>) -> Option<String> {
        let keys = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let cursor = keys.then(|| self.model.read(cx).cursor())?;
        cursor.map(str::to_owned)
    }
}

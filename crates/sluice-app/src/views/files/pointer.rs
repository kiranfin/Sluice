//! What the mouse and the keys do in a column.

use gpui_kit::{
    ClickEvent, Context, KeyDownEvent, KeyboardButton, Keystroke, Pixels, Point, Window,
};
use sluice_core::EntryKind;

use super::{
    column::ColumnView,
    side::{Dragged, Request, Side},
};
use crate::{
    components::DropTarget,
    model::{Pick, Place},
};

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

impl ColumnView {
    /// Takes what is dragged from the other side, and on the server also Explorer files,
    /// into the folder `into`.
    pub(super) fn target(&self, into: Place, cx: &mut Context<Self>) -> DropTarget<Dragged> {
        let side = self.side;
        let (view, folder) = (cx.entity(), into.clone());
        let target = DropTarget::new(
            move |drag: &Dragged| Side::of(&drag.from) != side,
            move |drag, _, cx| {
                let request = Request::Copy {
                    from: drag.from.clone(),
                    entries: drag.entries.clone(),
                    into: folder.clone(),
                };
                view.update(cx, |_, cx| cx.emit(request));
            },
        );
        let Place::Remote(folder) = into else {
            return target;
        };
        let view = cx.entity();
        target.paths(move |paths, _, cx| {
            let request = Request::Upload {
                paths: paths.to_vec(),
                into: folder.clone(),
            };
            view.update(cx, |_, cx| cx.emit(request));
        })
    }

    pub(super) fn click(
        &mut self,
        name: &str,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entered =
            matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter);
        let is_folder = self
            .model
            .read(cx)
            .shown()
            .iter()
            .any(|entry| entry.name == name && entry.kind == EntryKind::Folder);
        let open = is_folder && (entered || event.click_count() > 1);
        // A server file opens in the editor the same way a folder opens.
        let edit = !is_folder && self.side == Side::Remote && (entered || event.click_count() == 2);
        // A mouse click hands the keyboard to the column, so that its keys work; so does
        // opening a folder, because the focused row goes away.
        if open || !event.is_keyboard() {
            self.focus.focus(window, cx);
        }
        let modifiers = event.modifiers();
        let how = if modifiers.shift {
            Pick::Range
        } else if modifiers.control || event.is_keyboard() {
            Pick::Toggle
        } else {
            Pick::Only
        };
        self.model.update(cx, |column, cx| {
            if open {
                column.enter(name, cx);
            } else if edit {
                // Enter on one of several selected files opens them all.
                if !(entered && column.is_selected(name)) {
                    column.pick(name, Pick::Only, cx);
                }
            } else if event.click_count() <= 1 {
                column.pick(name, how, cx);
            }
        });
        if edit {
            cx.emit(Request::Edit);
        }
    }

    /// Opens the menu for the row `name`, which joins the selection if it is not in it.
    pub(super) fn row_menu(&mut self, name: &str, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.model.update(cx, |column, cx| {
            if !column.is_selected(name) {
                column.pick(name, Pick::Only, cx);
            }
        });
        cx.emit(Request::Menu(position));
    }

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
        if let Some(text) = written(&event.keystroke) {
            return self.jump_to(text, window, cx);
        }
        let extend = event.keystroke.modifiers.shift;
        // A focused button reacts to Enter by itself.
        let here = self.focus.is_focused(window);
        if event.keystroke.key == "enter" && here && self.side == Side::Remote {
            let selection = self.model.read(cx).selection();
            let files = selection.iter().all(|one| one.kind == EntryKind::File);
            if files && !selection.is_empty() {
                return cx.emit(Request::Edit);
            }
        }
        self.model
            .update(cx, |column, cx| match event.keystroke.key.as_str() {
                "backspace" => column.up(cx),
                "down" => column.step(true, extend, cx),
                "up" => column.step(false, extend, cx),
                "enter" if here => {
                    if let [entry] = column.selection().as_slice() {
                        column.enter(&entry.name, cx);
                    }
                }
                _ => {}
            });
    }

    /// Goes to the name that starts with what has been typed. The column takes the keyboard
    /// from a focused row, so that Enter opens what was jumped to.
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

    /// The column takes the keyboard and becomes the one menus apply to.
    pub(super) fn press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A click into the field being typed must not take the keyboard from it. A click
        // anywhere else moves the focus by itself.
        if !self.is_typing(window, cx) {
            self.focus.focus(window, cx);
        }
        cx.emit(Request::Activate(self.side));
    }
}

//! What the mouse does in a column.

use gpui_kit::{ClickEvent, Context, Pixels, Point, Window};
use sluice_core::EntryKind;

use super::{
    column::ColumnView,
    side::{Dragged, Request, Side},
};
use crate::{
    components::DropTarget,
    model::{Pick, Place},
};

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
                    entries: drag.entries.to_vec(),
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
        let is_folder = self
            .model
            .read(cx)
            .shown()
            .iter()
            .any(|entry| entry.name == name && entry.kind == EntryKind::Folder);
        let open = is_folder && event.click_count() > 1;
        // A server file opens in the editor the same way a folder opens.
        let edit = !is_folder && event.click_count() == 2;
        // The keyboard comes along, so that the keys of the column work.
        self.focus.focus(window, cx);
        let modifiers = event.modifiers();
        let how = if modifiers.shift {
            Pick::Range
        } else if modifiers.control {
            Pick::Toggle
        } else {
            Pick::Only
        };
        self.model.update(cx, |column, cx| {
            if open {
                column.enter(name, cx);
            } else if edit {
                column.pick(name, Pick::Only, cx);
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

    /// The column takes the keyboard and becomes the one menus apply to.
    pub(super) fn press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A list that was drawn anew in the middle of a pull never says that it ended.
        self.marking = None;
        // A click into the field being typed must not take the keyboard from it. A click
        // anywhere else moves the focus by itself.
        if !self.is_typing(window, cx) {
            self.focus.focus(window, cx);
        }
        cx.emit(Request::Activate(self.side));
    }
}

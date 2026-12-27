//! What the mouse does in a column.

use gpui_kit::{ClickEvent, Context, Pixels, Point, SharedString, Window};
use sluice_core::EntryKind;

use super::{
    column::ColumnView,
    side::{Dragged, Request, Side},
};
use crate::{
    components::DropTarget,
    model::{Pick, Place},
    strings,
};

impl ColumnView {
    /// Takes what is dragged into the folder `into`: copies from the other side, moves from
    /// this one, and on the server also uploads Explorer files.
    pub(super) fn target(&self, into: Place, cx: &mut Context<Self>) -> DropTarget<Dragged> {
        let (tab, side) = (self.tab, self.side);
        let (goes, said, over) = (into.clone(), into.clone(), into.clone());
        let (view, hovering) = (cx.entity(), cx.entity());
        let folder = into.clone();
        let target = DropTarget::new(
            move |drag: &Dragged| drag.tab == tab && drag.goes_into(&goes),
            move |drag, _, cx| {
                let request = dropped(drag, folder.clone());
                view.update(cx, |_, cx| cx.emit(request));
            },
        )
        .over(
            move |drag| effect(drag, &said),
            move |cx| {
                let request = Request::Hover(side, over.clone());
                hovering.update(cx, |_, cx| cx.emit(request));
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

/// What letting `drag` go over `into` asks for.
fn dropped(drag: &Dragged, into: Place) -> Request {
    let (from, entries) = (drag.from.clone(), drag.entries.to_vec());
    if Side::of(&from) == Side::of(&into) {
        Request::Move {
            from,
            entries,
            into,
        }
    } else {
        Request::Copy {
            from,
            entries,
            into,
        }
    }
}

/// What the chip says while `drag` is over `into`.
fn effect(drag: &Dragged, into: &Place) -> SharedString {
    match (Side::of(&drag.from), Side::of(into)) {
        (Side::Local, Side::Remote) => strings::UPLOAD.into(),
        (Side::Remote, Side::Local) => strings::DOWNLOAD.into(),
        _ => strings::move_into(&into.name()).into(),
    }
}

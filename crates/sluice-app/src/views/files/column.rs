//! One side of the file view: heading, path, sort headings and what fills the list.

use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, KeyboardButton, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, Render, Styled as _, Window, div,
};
use sluice_core::EntryKind;

use super::side::{Dragged, Request, Side};
use crate::{
    components::{ColumnHeader, DropTarget, IconButton, PanelHeading, drop_zone, panel, path_bar},
    format,
    model::{Catalog, Column, Listing, Pick, Place, Session},
    strings,
};

pub(super) struct ColumnView {
    pub(super) side: Side,
    pub(super) model: Entity<Column>,
    pub(super) session: Entity<Session>,
    pub(super) catalog: Entity<Catalog>,
    focus: FocusHandle,
    active: bool,
}

impl EventEmitter<Request> for ColumnView {}

impl ColumnView {
    pub(super) fn new(
        side: Side,
        model: Entity<Column>,
        session: Entity<Session>,
        catalog: Entity<Catalog>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            side,
            model,
            session,
            catalog,
            focus: cx.focus_handle(),
            active: side == Side::Local,
        }
    }

    pub(super) fn side(&self) -> Side {
        self.side
    }

    pub(super) fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    pub(super) fn model(&self) -> Entity<Column> {
        self.model.clone()
    }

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
            } else if event.click_count() <= 1 {
                column.pick(name, how, cx);
            }
        });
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

    fn key(&mut self, event: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        let extend = event.keystroke.modifiers.shift;
        // A focused button reacts to Enter by itself.
        let here = self.focus.is_focused(window);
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

    /// Makes menus and keys apply to this column.
    pub(super) fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        self.active = active;
        cx.notify();
    }

    fn press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.emit(Request::Activate(self.side));
    }

    fn tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let can_go_up = self
            .model
            .read(cx)
            .place()
            .is_some_and(|place| place.parent().is_some());
        let up = IconButton::new(
            self.side.id("local-up", "remote-up"),
            "parent",
            strings::PARENT_FOLDER,
            cx.listener(|this, _, _, cx| this.model.update(cx, Column::up)),
        )
        .enabled(can_go_up);
        let view = cx.entity();
        let crumbs = path_bar(
            self.side.id("local-path", "remote-path"),
            &self.steps(cx),
            move |index, _, cx| view.update(cx, |this, cx| this.jump(index, cx)),
            cx,
        );
        let mut tools = vec![up.into_any_element(), crumbs];
        if self.side == Side::Local {
            let choose = IconButton::new(
                "choose-folder",
                "folder",
                strings::CHOOSE_FOLDER,
                cx.listener(|_, _, _, cx| Self::choose_folder(cx)),
            );
            tools.push(choose.into_any_element());
        }
        tools
    }

    fn heading(&self, cx: &mut Context<Self>) -> PanelHeading {
        let (icon, title) = match self.side {
            Side::Local => ("pc", strings::THIS_PC.into()),
            Side::Remote => {
                let server = self.session.read(cx).server(cx);
                let name = server.map(|server| server.name.clone().into());
                ("server", name.unwrap_or_else(|| strings::SERVER.into()))
            }
        };
        PanelHeading {
            icon,
            title,
            active: self.active,
            tools: self.tools(cx),
        }
    }

    /// How much is in the folder and in the selection.
    fn summary(&self, cx: &App) -> String {
        let column = self.model.read(cx);
        if *column.listing() != Listing::Ready {
            return String::new();
        }
        let selection = column.selection();
        let size = selection
            .iter()
            .filter(|entry| entry.kind == EntryKind::File)
            .map(|entry| entry.size)
            .sum();
        strings::folder_summary(
            column.shown().len(),
            selection.len(),
            (size > 0).then(|| format::size(size)).as_deref(),
        )
    }

    fn header(&self, cx: &mut Context<Self>) -> ColumnHeader {
        let view = cx.entity();
        let order = self.model.read(cx).sort(cx);
        let id = self.side.id("local-sort", "remote-sort");
        ColumnHeader::new(id, order, move |key, _, cx| {
            view.update(cx, |this, cx| {
                this.model.update(cx, |column, cx| column.sort_by(key, cx));
            });
        })
        .with_status(self.side == Side::Local)
    }
}

impl Render for ColumnView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = self.body(cx);
        if let Some(place) = self.model.read(cx).place().cloned() {
            let target = self.target(place, cx);
            let id = self.side.id("local-drop", "remote-drop");
            content = drop_zone(id, content, target, cx);
        }
        // Without a connection the server side has nothing to sort.
        let header = (!self.offers_connections(cx)).then(|| self.header(cx));
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .children(header)
            .child(div().flex_1().min_h_0().child(content));
        let heading = self.heading(cx);
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event, window, cx| this.key(event, window, cx)))
            .capture_any_mouse_down(cx.listener(|this, _, window, cx| this.press(window, cx)))
            // The rows take the right button before this does.
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.model.update(cx, Column::deselect);
                    cx.emit(Request::Menu(event.position));
                }),
            )
            .child(panel(
                self.side.id("local", "remote"),
                heading,
                body,
                self.summary(cx),
                cx,
            ))
    }
}

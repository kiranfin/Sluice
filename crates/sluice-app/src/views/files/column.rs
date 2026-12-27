//! One side of the file view: heading, path, sort headings and what fills the list.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, App, Context, Entity, EntityId, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, NavigationDirection, ParentElement as _, Render,
    Role, StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use sluice_core::{TypeAhead, Way};

use super::{
    editor::Editor,
    filter::FilterField,
    path::Address,
    side::{Request, Side},
};
use crate::{
    components::{drop_zone, panel},
    model::{Catalog, Column, Edits, Frame, Listing, Selection, Session},
    views::areas,
};

pub(super) struct ColumnView {
    pub(super) side: Side,
    /// The view both columns belong to.
    pub(super) tab: EntityId,
    pub(super) model: Entity<Column>,
    pub(super) session: Entity<Session>,
    pub(super) catalog: Entity<Catalog>,
    pub(super) edits: Entity<Edits>,
    pub(super) focus: FocusHandle,
    pub(super) active: bool,
    /// The path while it is typed.
    pub(super) address: Option<Address>,
    /// How wide the path bar was drawn last.
    pub(super) path_width: Rc<Cell<f32>>,
    /// The name that is typed into a row.
    pub(super) editor: Option<Editor>,
    /// The field of the filter while it is open.
    pub(super) filter: Option<FilterField>,
    /// What has been typed into the list to jump to a name.
    pub(super) ahead: TypeAhead,
    /// While a frame is pulled: what was selected before it, and what it does with that.
    pub(super) marking: Option<(Selection, Frame)>,
}

impl EventEmitter<Request> for ColumnView {}

impl ColumnView {
    pub(super) fn new(
        (side, tab): (Side, EntityId),
        model: Entity<Column>,
        session: Entity<Session>,
        (catalog, edits): (Entity<Catalog>, Entity<Edits>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&model, window, |this, _, window, cx| {
            this.drop_outdated_fields(window, cx);
            cx.notify();
        })
        .detach();
        cx.observe(&edits, |_, _, cx| cx.notify()).detach();
        let focus = areas::stop(
            match side {
                Side::Local => areas::THIS_PC,
                Side::Remote => areas::SERVER,
            },
            cx,
        );
        // Also when Tab brought the keyboard here, menus and keys apply to this column.
        cx.on_focus(&focus, window, |this, _, cx| {
            cx.emit(Request::Activate(this.side));
        })
        .detach();
        Self {
            side,
            tab,
            model,
            session,
            catalog,
            edits,
            focus,
            active: side == Side::Local,
            address: None,
            path_width: Rc::default(),
            editor: None,
            filter: None,
            ahead: TypeAhead::default(),
            marking: None,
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

    /// Makes menus and keys apply to this column.
    pub(super) fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        self.active = active;
        cx.notify();
    }

    /// Goes back or forward through the folders this side has shown.
    pub(super) fn travel(&mut self, way: Way, cx: &mut Context<Self>) {
        self.model.update(cx, |column, cx| column.travel(way, cx));
    }

    /// Whether there are rows to see, and not a text about why there are none.
    fn lists_rows(&self, cx: &App) -> bool {
        let column = self.model.read(cx);
        *column.listing() == Listing::Ready && !column.shown().is_empty()
    }

    /// The list and, while a name cannot be used, why.
    fn content(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let mut content = self.body(window, cx);
        if let Some(place) = self.model.read(cx).place().cloned() {
            let target = self.target(place, cx);
            let id = self.side.id("local-drop", "remote-drop");
            content = drop_zone(id, content, target, cx);
        }
        content
    }
}

impl Render for ColumnView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.content(window, cx);
        // Without a connection the server side has nothing to sort.
        let header = (!self.offers_connections(cx)).then(|| self.header(cx));
        let heading = self.heading(cx);
        let whose = heading.title.clone();
        // To a screen reader the rows are a list, and the side they are on is named.
        let rows = div()
            .id(self.side.id("local-list", "remote-list"))
            .when(self.lists_rows(cx), |rows| {
                rows.role(Role::ListBox).aria_label(whose.clone())
            })
            .flex_1()
            .min_h_0()
            .child(content);
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .children(self.filter_row(window, cx))
            .children(header)
            .child(rows)
            .children(self.refusal(cx));
        div()
            .id(self.side.id("local-side", "remote-side"))
            .role(Role::Group)
            .aria_label(whose)
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .capture_any_mouse_down(cx.listener(|this, _, window, cx| this.press(window, cx)))
            // The side buttons of the mouse act on the side under the pointer.
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _, _, cx| this.travel(Way::Back, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|this, _, _, cx| this.travel(Way::Forward, cx)),
            )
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

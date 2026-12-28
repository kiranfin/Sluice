//! The two columns side by side: which of them shows and which one menus and keys apply to.

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};
use sluice_core::{Layout, Panes};

use super::{Files, Side, column::ColumnView};
use crate::{
    components::{Limits, Split},
    model::{Column, Place},
};

/// How narrow a column can be dragged.
const COLUMN_MIN: f32 = 260.;

impl Files {
    pub(super) fn activate(&mut self, side: Side, cx: &mut Context<Self>) {
        if self.active != side {
            self.active = side;
            for view in [&self.local, &self.remote] {
                view.update(cx, |view, cx| view.set_active(view.side() == side, cx));
            }
            cx.notify();
        }
    }

    pub(super) fn view(&self, side: Side) -> &Entity<ColumnView> {
        match side {
            Side::Local => &self.local,
            Side::Remote => &self.remote,
        }
    }

    pub(super) fn column(&self, side: Side, cx: &gpui_kit::App) -> Entity<Column> {
        self.view(side).read(cx).model()
    }

    pub(super) fn place(&self, side: Side, cx: &gpui_kit::App) -> Option<Place> {
        self.column(side, cx).read(cx).place().cloned()
    }

    /// The columns the layout shows, this PC first.
    pub(super) fn visible_sides(&self, cx: &gpui_kit::App) -> &'static [Side] {
        match self.catalog.read(cx).settings().layout.panes {
            Panes::Both => &[Side::Local, Side::Remote],
            Panes::ServerOnly => &[Side::Remote],
        }
    }

    /// Menus and keys never apply to a column that is not on screen.
    pub(super) fn keep_active_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.visible_sides(cx).contains(&self.active) {
            return;
        }
        let had_keyboard = self
            .view(self.active)
            .read(cx)
            .focus_handle()
            .is_focused(window);
        // What is selected out of sight must not be acted on later.
        self.column(self.active, cx).update(cx, Column::deselect);
        self.activate(Side::Remote, cx);
        if had_keyboard {
            self.take_keyboard(window, cx);
        }
    }

    pub(super) fn close_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.view(self.active)
            .update(cx, |view, cx| view.close_filter(window, cx))
    }

    pub(super) fn columns(&self, cx: &mut Context<Self>) -> AnyElement {
        let layout = &self.catalog.read(cx).settings().layout;
        let share = Layout::share(layout.split_share.unwrap_or(Layout::WHOLE / 2));
        if layout.panes == Panes::ServerOnly {
            return div()
                .flex_1()
                .min_h_0()
                .child(self.remote.clone())
                .into_any_element();
        }
        let limits = Limits {
            sized: (COLUMN_MIN, f32::MAX),
            rest: COLUMN_MIN,
        };
        let (catalog, reset) = (self.catalog.clone(), self.catalog.clone());
        let split = Split::columns(
            "split-columns",
            share,
            limits,
            self.local.clone(),
            self.remote.clone(),
        )
        .on_resize(move |share, _, cx| {
            let share = Some(Layout::thousandths(share));
            catalog.update(cx, |catalog, cx| {
                catalog.drag_settings(move |settings| settings.layout.split_share = share, cx);
            });
        })
        // Without a share both lists are equal.
        .on_reset(move |_, cx| {
            reset.update(cx, |catalog, cx| {
                catalog.change_settings(|settings| settings.layout.split_share = None, cx);
            });
        });
        div().flex_1().min_h_0().child(split).into_any_element()
    }
}

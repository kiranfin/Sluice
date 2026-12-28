//! What stands above and below the list of a column.

use gpui_kit::{AnyElement, App, Context, IntoElement as _};
use sluice_core::{Chord, ColumnWidths, EntryKind};

use super::{Command, column::ColumnView, side::Side};
use crate::{
    components::{ColumnHeader, IconButton, PanelHeading},
    format,
    model::{Column, Listing},
    strings,
    views::keys,
};

impl ColumnView {
    fn tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let can_go_up = self
            .model
            .read(cx)
            .place()
            .is_some_and(|place| place.parent().is_some());
        let backspace = keys::label(&Chord::plain("backspace"));
        let up = IconButton::new(
            self.side.id("local-up", "remote-up"),
            "parent",
            keys::keyed(strings::PARENT_FOLDER, Some(backspace)),
            cx.listener(|this, _, _, cx| this.model.update(cx, Column::up)),
        )
        .enabled(can_go_up);
        let mut tools = vec![up.into_any_element(), self.path(cx)];
        if self.side == Side::Local {
            let choose = IconButton::new(
                "choose-folder",
                "folder",
                keys::keyed(strings::CHOOSE_FOLDER, Command::ChooseFolder.written(cx)),
                cx.listener(|_, _, _, cx| Self::choose_folder(cx)),
            );
            tools.push(choose.into_any_element());
        }
        tools
    }

    pub(super) fn heading(&self, cx: &mut Context<Self>) -> PanelHeading {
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
    pub(super) fn summary(&self, cx: &App) -> String {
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
        let filtered = column.filter().is_some_and(|text| !text.trim().is_empty());
        strings::folder_summary(
            column.shown().len(),
            filtered.then(|| column.listed().len()),
            selection.len(),
            (size > 0).then(|| format::size(size)).as_deref(),
        )
    }

    /// The widths of this column's list, which the user can drag.
    pub(super) fn widths(&self, cx: &App) -> ColumnWidths {
        let layout = &self.catalog.read(cx).settings().layout;
        match self.side {
            Side::Local => layout.local_columns,
            Side::Remote => layout.remote_columns,
        }
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> ColumnHeader {
        let view = cx.entity();
        let order = self.model.read(cx).sort(cx);
        let id = self.side.id("local-sort", "remote-sort");
        let (side, catalog) = (self.side, self.catalog.clone());
        ColumnHeader::new(id, order, move |key, _, cx| {
            view.update(cx, |this, cx| {
                this.model.update(cx, |column, cx| column.sort_by(key, cx));
            });
        })
        .with_status(self.side == Side::Local)
        .widths(self.widths(cx), move |key, width, _, cx| {
            catalog.update(cx, |catalog, cx| {
                catalog.drag_settings(
                    move |settings| match side {
                        Side::Local => settings.layout.local_columns.resize(key, width),
                        Side::Remote => settings.layout.remote_columns.resize(key, width),
                    },
                    cx,
                );
            });
        })
    }
}

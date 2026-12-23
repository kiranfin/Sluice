//! The rows of a column: what they show, and what can be done with them by mouse.

use std::ops::Range;

use gpui_kit::{AnyElement, Context, Pixels, Point, SharedString};
use jiff::tz::TimeZone;
use sluice_core::{Entry, EntryKind, FileKind, Mark};

use super::{
    column::ColumnView,
    side::{Dragged, Side},
};
use crate::{
    components::{FileEntry, FileRow, Status, file_list},
    format, strings,
};

impl ColumnView {
    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let column = self.model.read(cx);
        let shown = column.shown();
        let count = shown.len();
        let id = self.side().list_id();
        let (now, zone) = (crate::model::now(), TimeZone::system());
        let rows = cx.processor(
            move |this: &mut Self, range: Range<usize>, _, cx: &mut Context<Self>| {
                range
                    .filter_map(|index| {
                        let entry = shown.get(index)?;
                        let mark = this.model.read(cx).mark(&entry.name);
                        let row = file_entry(entry, mark, now, &zone);
                        Some(this.row((id, index), entry, row, cx))
                    })
                    .collect()
            },
        );
        file_list(id, count, &column.scroll, rows)
    }

    fn row(
        &self,
        id: (&'static str, usize),
        entry: &Entry,
        shown: FileEntry,
        cx: &mut Context<Self>,
    ) -> FileRow {
        let column = self.model.read(cx);
        let chosen = column.is_selected(&entry.name);
        // A selected row takes the whole selection with it.
        let entries = if chosen {
            column.selection()
        } else {
            vec![entry.clone()]
        };
        let place = column.place().cloned();
        let name = entry.name.clone();
        let click = cx.listener(move |this: &mut Self, event, window, cx| {
            this.click(&name, event, window, cx);
        });
        let name = entry.name.clone();
        let menu = cx.listener(move |this: &mut Self, position: &Point<Pixels>, _, cx| {
            this.row_menu(&name, *position, cx);
        });
        let mut row = FileRow::new(id, shown, chosen, click)
            .with_status(self.side() == Side::Local)
            .on_menu(move |position, window, cx| menu(&position, window, cx));
        let Some(place) = place else {
            return row;
        };
        if entry.kind == EntryKind::Folder
            && let Some(child) = place.child(&entry.name)
        {
            row = row.droppable(self.target(child, cx));
        }
        let chip: SharedString = match entries.as_slice() {
            [one] => one.name.clone().into(),
            many => strings::selected(many.len()).into(),
        };
        row.draggable(
            Dragged {
                from: place,
                entries,
            },
            chip,
        )
    }
}

fn file_entry(entry: &Entry, mark: Option<Mark>, now: i64, zone: &TimeZone) -> FileEntry {
    let is_folder = entry.kind == EntryKind::Folder;
    FileEntry {
        kind: FileKind::of(&entry.name, is_folder),
        name: entry.name.clone().into(),
        size: if is_folder {
            SharedString::default()
        } else {
            format::size(entry.size).into()
        },
        date: entry
            .modified
            .map_or_else(SharedString::default, |modified| {
                format::date(modified, now, zone).into()
            }),
        status: mark.map(|mark| match mark {
            Mark::New => Status::New,
            Mark::Changed => Status::Changed,
            Mark::ServerNewer => Status::ServerNewer,
        }),
        hidden: entry.hidden,
    }
}

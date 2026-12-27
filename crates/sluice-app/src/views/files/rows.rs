//! The rows of a column: what they show, and what can be done with them by mouse.

use std::{ops::Range, rc::Rc};

use gpui_kit::{AnyElement, App, Context, Pixels, Point, SharedString, Window};
use jiff::tz::TimeZone;
use sluice_core::{Entry, EntryKind, FileKind, Mark, marked};

use super::{
    column::ColumnView,
    editor::Naming,
    side::{Dragged, Side},
};
use crate::{
    components::{Cursor, FileEntry, FileRow, Status, file_list},
    format,
    model::Column,
    strings,
};

impl ColumnView {
    pub(super) fn list(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let column = self.model.read(cx);
        let shown = column.shown();
        // A new folder has a row of its own, above the ones that exist.
        let added = usize::from(self.adds_folder());
        let count = shown.len() + added;
        let id = self.side().list_id();
        let (now, zone) = (crate::model::now(), TimeZone::system());
        let ringed = self.ringed(window, cx);
        // Once for all rows: every selected one carries the whole selection.
        let selection = Selected::of(column);
        let rows = cx.processor(
            move |this: &mut Self, range: Range<usize>, _, cx: &mut Context<Self>| {
                range
                    .filter_map(|index| {
                        let Some(index_below) = index.checked_sub(added) else {
                            return this.new_row((id, index), cx);
                        };
                        let entry = shown.get(index_below)?;
                        let column = this.model.read(cx);
                        let mark = column.mark(&entry.name);
                        let mut row = file_entry(entry, mark, now, &zone);
                        if let Some(filter) = column.filter() {
                            row.marked = marked(filter, &entry.name);
                        }
                        if this.is_edited(&entry.name, cx) {
                            row.note = Some(strings::OPEN_IN_EDITOR.into());
                        }
                        let cursor = if ringed.as_ref() == Some(&entry.name) {
                            Cursor::Ringed
                        } else if column.cursor() == Some(entry.name.as_str()) {
                            Cursor::Here
                        } else {
                            Cursor::Away
                        };
                        let row = this.row((id, index), (entry, row), &selection, cx);
                        Some(row.cursor(cursor))
                    })
                    .collect()
            },
        );
        let scroll = column.scroll.clone();
        let list = file_list(id, count, &scroll, rows);
        self.marking(list, (&scroll, count), cx)
    }

    /// Whether a folder is being named that does not exist yet.
    pub(super) fn adds_folder(&self) -> bool {
        self.editor
            .as_ref()
            .is_some_and(|editor| matches!(editor.naming, Naming::NewFolder))
    }

    fn new_row(&self, id: (&'static str, usize), cx: &mut Context<Self>) -> Option<FileRow> {
        let editor = self.editor.as_ref()?;
        let shown = FileEntry {
            name: strings::NEW_FOLDER.into(),
            marked: Vec::new(),
            kind: FileKind::Folder,
            size: SharedString::default(),
            date: SharedString::default(),
            status: None,
            note: None,
            hidden: false,
        };
        let row = self.bare_row(id, shown, false, |_, _, _| {}, cx);
        Some(row.editing(&editor.field, Self::escape(cx)))
    }

    /// Gives up the name being typed.
    fn escape(cx: &mut Context<Self>) -> impl Fn(&mut Window, &mut App) + 'static {
        let view = cx.entity();
        move |window, cx| view.update(cx, |this, cx| this.close_editor(window, cx))
    }

    fn bare_row(
        &self,
        id: (&'static str, usize),
        shown: FileEntry,
        chosen: bool,
        click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> FileRow {
        FileRow::new(id, shown, chosen, click)
            .with_status(self.side() == Side::Local)
            .widths(self.widths(cx))
    }

    fn row(
        &self,
        id: (&'static str, usize),
        (entry, shown): (&Entry, FileEntry),
        selection: &Selected,
        cx: &mut Context<Self>,
    ) -> FileRow {
        let column = self.model.read(cx);
        let chosen = column.is_selected(&entry.name);
        // A selected row takes the whole selection with it.
        let (entries, chip) = if chosen {
            (Rc::clone(&selection.entries), selection.chip.clone())
        } else {
            (Rc::new(vec![entry.clone()]), entry.name.clone().into())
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
        let row = self.bare_row(id, shown, chosen, click, cx);
        let renamed = self.editor.as_ref().filter(
            |editor| matches!(&editor.naming, Naming::Rename(other) if other.name == entry.name),
        );
        if let Some(editor) = renamed {
            return row.editing(&editor.field, Self::escape(cx));
        }
        let mut row = row.on_menu(move |position, window, cx| menu(&position, window, cx));
        let Some(place) = place else {
            return row;
        };
        if entry.kind == EntryKind::Folder
            && let Some(child) = place.child(&entry.name)
        {
            row = row.droppable(self.target(child, cx));
        }
        // A row the frame has only just marked stays as it was when the button went down,
        // or the pull over it would turn into dragging it.
        let anywhere = chosen && self.marking.is_none();
        row.draggable(
            Dragged {
                tab: self.tab,
                from: place,
                entries,
            },
            chip,
            anywhere,
        )
    }
}

/// What is selected in a column, as every selected row carries it.
struct Selected {
    entries: Rc<Vec<Entry>>,
    /// What follows the pointer: the one name, or how many there are.
    chip: SharedString,
}

impl Selected {
    fn of(column: &Column) -> Self {
        let entries = column.selection();
        let chip = match entries.as_slice() {
            [one] => one.name.clone().into(),
            many => strings::selected(many.len()).into(),
        };
        Self {
            entries: Rc::new(entries),
            chip,
        }
    }
}

fn file_entry(entry: &Entry, mark: Option<Mark>, now: i64, zone: &TimeZone) -> FileEntry {
    let is_folder = entry.kind == EntryKind::Folder;
    FileEntry {
        kind: FileKind::of(&entry.name, is_folder),
        name: entry.name.clone().into(),
        marked: Vec::new(),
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
        note: None,
        hidden: entry.hidden,
    }
}

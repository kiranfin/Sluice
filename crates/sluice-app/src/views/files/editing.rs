//! Editing the selected server file, and marking the rows of files that are open.

use gpui_kit::{App, Context};
use sluice_core::{EditWith, EntryKind, FileKind, Language, RemotePath};

use super::{Files, column::ColumnView, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::Place,
    strings,
};

impl Files {
    /// The server file that "Bearbeiten" would open, with its size: the only one selected,
    /// and not a picture. SVG is a picture that is written as text.
    pub(super) fn editable(&self, cx: &App) -> Option<(RemotePath, u64)> {
        let (_, folder, entries) = self.selection(cx)?;
        let (Place::Remote(folder), [entry]) = (folder, entries.as_slice()) else {
            return None;
        };
        self.connection(cx)?;
        let written = Language::of(&entry.name, "") != Language::PLAIN;
        let picture = FileKind::of(&entry.name, false) == FileKind::Image && !written;
        let file = entry.kind == EntryKind::File && !picture;
        let path = file.then(|| folder.join(&entry.name)).flatten()?;
        Some((path, entry.size))
    }

    pub(super) fn edit_selection(&mut self, cx: &mut Context<Self>) {
        if let (Some((path, size)), Some((server, files))) =
            (self.editable(cx), self.connection(cx))
        {
            let owner = (server.id, server.name);
            self.edits
                .update(cx, |edits, cx| edits.open(owner, files, path, size, cx));
        }
    }

    /// The menu entry that leaves the editor in Sluice out. Where "Bearbeiten" already
    /// opens another program, it would say the same twice.
    pub(super) fn outside_line(&self, cx: &Context<Self>) -> Option<MenuLine> {
        let built_in = self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn;
        self.editable(cx).filter(|_| built_in)?;
        let view = cx.entity();
        let item = MenuItem::new(strings::EDIT_OUTSIDE_ENTRY, move |_, cx| {
            view.update(cx, Self::edit_outside);
        });
        Some(MenuLine::Item(item))
    }

    fn edit_outside(&mut self, cx: &mut Context<Self>) {
        if let (Some((path, size)), Some((server, files))) =
            (self.editable(cx), self.connection(cx))
        {
            let owner = (server.id, server.name);
            self.edits.update(cx, |edits, cx| {
                edits.open_outside(owner, files, path, size, cx);
            });
        }
    }

    /// The menu entry that ends the edit of the selected file, if it has one.
    pub(super) fn finish_line(&self, cx: &App) -> Option<MenuLine> {
        let (path, _) = self.editable(cx)?;
        let (server, _) = self.connection(cx)?;
        let id = self.edits.read(cx).open_at(&server.id, &path)?;
        let edits = self.edits.clone();
        let item = MenuItem::new(strings::FINISH_EDIT, move |_, cx| {
            edits.update(cx, |edits, cx| edits.finish(id, cx));
        });
        Some(MenuLine::Item(item))
    }
}

impl ColumnView {
    /// Whether the entry `name` of this column is open in the editor.
    pub(super) fn is_edited(&self, name: &str, cx: &App) -> bool {
        if self.side != Side::Remote {
            return false;
        }
        let Some(server) = self.session.read(cx).chosen() else {
            return false;
        };
        let Some(Place::Remote(folder)) = self.model.read(cx).place() else {
            return false;
        };
        let path = folder.join(name);
        path.is_some_and(|path| self.edits.read(cx).open_at(server, &path).is_some())
    }
}

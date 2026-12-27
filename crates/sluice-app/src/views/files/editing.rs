//! Editing the selected server files, and marking the rows of files that are open.

use gpui_kit::{App, Context};
use sluice_core::{EditWith, Entry, EntryKind, FileKind, Language, RemotePath};

use super::{Files, column::ColumnView, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::Place,
    strings,
};

impl Files {
    /// The server files that "Bearbeiten" would open, with their sizes: the selected ones,
    /// but for folders and pictures. SVG is a picture that is written as text.
    pub(super) fn editable(&self, cx: &App) -> Vec<(RemotePath, u64)> {
        let Some((_, Place::Remote(folder), entries)) = self.selection(cx) else {
            return Vec::new();
        };
        if self.connection(cx).is_none() {
            return Vec::new();
        }
        let editable = |entry: &Entry| {
            let written = Language::of(&entry.name, "") != Language::PLAIN;
            let picture = FileKind::of(&entry.name, false) == FileKind::Image && !written;
            let file = entry.kind == EntryKind::File && !picture;
            let path = file.then(|| folder.join(&entry.name)).flatten()?;
            Some((path, entry.size))
        };
        entries.iter().filter_map(editable).collect()
    }

    /// The same if exactly one entry is selected.
    fn editable_one(&self, cx: &App) -> Option<(RemotePath, u64)> {
        let (.., entries) = self.selection(cx)?;
        let one = (entries.len() == 1).then(|| self.editable(cx))?;
        one.into_iter().next()
    }

    pub(super) fn edit_selection(&mut self, cx: &mut Context<Self>) {
        let chosen = self.editable(cx);
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let owner = (server.id, server.name);
        self.edits.update(cx, |edits, cx| {
            edits.open_several(&owner, &files, chosen, cx);
        });
    }

    /// The menu entry that leaves the editor in Sluice out. Where "Bearbeiten" already
    /// opens another program, it would say the same twice.
    pub(super) fn outside_line(&self, cx: &Context<Self>) -> Option<MenuLine> {
        let built_in = self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn;
        self.editable_one(cx).filter(|_| built_in)?;
        let view = cx.entity();
        let item = MenuItem::new(strings::EDIT_OUTSIDE_ENTRY, move |_, cx| {
            view.update(cx, Self::edit_outside);
        });
        Some(MenuLine::Item(item))
    }

    fn edit_outside(&mut self, cx: &mut Context<Self>) {
        if let (Some((path, size)), Some((server, files))) =
            (self.editable_one(cx), self.connection(cx))
        {
            let owner = (server.id, server.name);
            self.edits.update(cx, |edits, cx| {
                edits.open_outside(owner, files, path, size, cx);
            });
        }
    }

    /// The menu entry that ends the edit of the selected file, if it has one.
    pub(super) fn finish_line(&self, cx: &App) -> Option<MenuLine> {
        let (path, _) = self.editable_one(cx)?;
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

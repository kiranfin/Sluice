//! Editing the selected server file, and marking the rows of files that are open.

use gpui_kit::{App, Context};
use sluice_core::{EntryKind, FileKind, RemotePath};

use super::{Files, column::ColumnView, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::Place,
    strings,
};

impl Files {
    /// The server file that "Bearbeiten" would open: the only one selected, and not a
    /// picture.
    pub(super) fn editable(&self, cx: &App) -> Option<RemotePath> {
        let (_, folder, entries) = self.selection(cx)?;
        let (Place::Remote(folder), [entry]) = (folder, entries.as_slice()) else {
            return None;
        };
        self.connection(cx)?;
        let picture = FileKind::of(&entry.name, false) == FileKind::Image;
        let file = entry.kind == EntryKind::File && !picture;
        file.then(|| folder.join(&entry.name)).flatten()
    }

    pub(super) fn edit_selection(&mut self, cx: &mut Context<Self>) {
        if let (Some(path), Some((server, files))) = (self.editable(cx), self.connection(cx)) {
            let owner = (server.id, server.name);
            self.edits
                .update(cx, |edits, cx| edits.open(owner, files, path, cx));
        }
    }

    /// The menu entry that ends the edit of the selected file, if it has one.
    pub(super) fn finish_line(&self, cx: &App) -> Option<MenuLine> {
        let path = self.editable(cx)?;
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

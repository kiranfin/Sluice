//! Editing the selected files of either side, and marking the rows of files that are open.

use std::path::PathBuf;

use gpui_kit::{App, Context};
use sluice_core::{EditWith, Entry, EntryKind, FileKind, Language, RemotePath};

use super::{Files, column::ColumnView, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::Place,
    strings,
};

/// The files that "Bearbeiten" would open, on whichever side they are, with their sizes.
pub(super) enum Editable {
    Server(Vec<(RemotePath, u64)>),
    Local(Vec<(PathBuf, u64)>),
}

impl Editable {
    pub(super) fn is_empty(&self) -> bool {
        match self {
            Self::Server(files) => files.is_empty(),
            Self::Local(files) => files.is_empty(),
        }
    }
}

/// Files that are text, or may be: not folders and not pictures. SVG is a picture that is
/// written as text.
fn is_editable(entry: &Entry) -> bool {
    let written = Language::of(&entry.name, "") != Language::PLAIN;
    let picture = FileKind::of(&entry.name, false) == FileKind::Image && !written;
    entry.kind == EntryKind::File && !picture
}

impl Files {
    /// Whether "Bearbeiten" would open anything, without gathering what.
    pub(super) fn can_edit(&self, cx: &App) -> bool {
        self.selection(cx).is_some_and(|(_, place, entries)| {
            let reachable = matches!(place, Place::Local(_)) || self.connection(cx).is_some();
            reachable && entries.iter().any(is_editable)
        })
    }

    /// The selected files that the editor takes. A server needs its connection for that.
    pub(super) fn editable(&self, cx: &App) -> Editable {
        let Some((_, place, entries)) = self.selection(cx) else {
            return Editable::Local(Vec::new());
        };
        let chosen = entries.iter().filter(|entry| is_editable(entry));
        match place {
            Place::Remote(folder) if self.connection(cx).is_some() => Editable::Server(
                chosen
                    .filter_map(|entry| Some((folder.join(&entry.name)?, entry.size)))
                    .collect(),
            ),
            Place::Local(folder) => Editable::Local(
                chosen
                    .map(|entry| (folder.join(&entry.name), entry.size))
                    .collect(),
            ),
            Place::Remote(_) => Editable::Local(Vec::new()),
        }
    }

    /// The same if exactly one entry is selected.
    fn editable_one(&self, cx: &App) -> Option<Editable> {
        let (.., entries) = self.selection(cx)?;
        let one = (entries.len() == 1).then(|| self.editable(cx))?;
        (!one.is_empty()).then_some(one)
    }

    pub(super) fn edit_selection(&mut self, cx: &mut Context<Self>) {
        match self.editable(cx) {
            Editable::Server(chosen) => {
                let Some((server, files)) = self.connection(cx) else {
                    return;
                };
                let owner = (server.id, server.name);
                self.edits.update(cx, |edits, cx| {
                    edits.open_several(&owner, &files, chosen, cx);
                });
            }
            Editable::Local(chosen) => {
                self.edits
                    .update(cx, |edits, cx| edits.open_local(chosen, cx));
            }
        }
    }

    /// The menu entry that leaves the editor in Sluice out. Where "Bearbeiten" already
    /// opens another program, it would say the same twice.
    pub(super) fn outside_line(&self, cx: &Context<Self>) -> Option<MenuLine> {
        if !self.can_edit_outside(cx) {
            return None;
        }
        let view = cx.entity();
        let item = MenuItem::new(strings::EDIT_OUTSIDE_ENTRY, move |_, cx| {
            view.update(cx, Self::edit_outside);
        });
        Some(MenuLine::Item(item))
    }

    /// Whether the selection is one file that another program could be asked to open.
    pub(crate) fn can_edit_outside(&self, cx: &App) -> bool {
        let built_in = self.catalog.read(cx).settings().edit_with == EditWith::BuiltIn;
        built_in && self.editable_one(cx).is_some()
    }

    /// Opens the selected file in the program Windows has for it.
    pub(crate) fn edit_outside(&mut self, cx: &mut Context<Self>) {
        match self.editable_one(cx) {
            Some(Editable::Server(chosen)) => {
                if let (Some(&(ref path, size)), Some((server, files))) =
                    (chosen.first(), self.connection(cx))
                {
                    let (owner, path) = ((server.id, server.name), path.clone());
                    self.edits.update(cx, |edits, cx| {
                        edits.open_outside(owner, files, path, size, cx);
                    });
                }
            }
            Some(Editable::Local(chosen)) => {
                if let Some((path, _)) = chosen.first() {
                    self.edits
                        .update(cx, |edits, cx| edits.launch_local(path, cx));
                }
            }
            None => {}
        }
    }

    /// The menu entry that ends the edit of the selected file, if it has one.
    pub(super) fn finish_line(&self, cx: &App) -> Option<MenuLine> {
        let id = match self.editable_one(cx)? {
            Editable::Server(chosen) => {
                let (server, _) = self.connection(cx)?;
                let (path, _) = chosen.first()?;
                self.edits.read(cx).open_at(&server.id, path)?
            }
            Editable::Local(chosen) => {
                let (path, _) = chosen.first()?;
                self.edits.read(cx).local_at(path)?
            }
        };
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
        let edits = self.edits.read(cx);
        match self.model.read(cx).place() {
            Some(Place::Local(folder)) if self.side == Side::Local => {
                edits.local_at(&folder.join(name)).is_some()
            }
            Some(Place::Remote(folder)) if self.side == Side::Remote => {
                let server = self.session.read(cx).chosen();
                let path = folder.join(name);
                server
                    .zip(path)
                    .is_some_and(|(server, path)| edits.open_at(server, &path).is_some())
            }
            _ => false,
        }
    }
}

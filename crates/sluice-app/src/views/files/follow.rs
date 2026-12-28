//! Which file "Log ansehen" means.

use gpui_kit::{App, Context};
use sluice_core::{EntryKind, FileKind, RemotePath, is_packed};

use super::{Files, FilesEvent};
use crate::model::Place;

impl Files {
    /// The one selected server file, if it can be read as text line by line. Only a
    /// connected SFTP server runs what follows it.
    pub(super) fn followable(&self, cx: &App) -> Option<RemotePath> {
        if !self.speaks_sftp(cx) {
            return None;
        }
        let (_, folder, entries) = self.selection(cx)?;
        let (Place::Remote(folder), [entry]) = (folder, entries.as_slice()) else {
            return None;
        };
        let text = entry.kind == EntryKind::File
            && FileKind::of(&entry.name, false) != FileKind::Image
            && !is_packed(&entry.name);
        text.then(|| folder.join(&entry.name)).flatten()
    }

    pub(super) fn follow_selection(&self, cx: &mut Context<Self>) {
        if let Some(path) = self.followable(cx) {
            cx.emit(FilesEvent::FollowLog(path));
        }
    }
}

//! Which folder "Terminal hier öffnen" means.

use gpui_kit::{App, Context};
use sluice_core::{EntryKind, RemotePath};

use super::{Files, FilesEvent, side::Side};
use crate::model::Place;

impl Files {
    /// The one selected server folder, else the server folder on screen. Only a connected
    /// SFTP server has a shell.
    pub(super) fn terminal_folder(&self, cx: &App) -> Option<RemotePath> {
        if !self.speaks_sftp(cx) {
            return None;
        }
        let Some(Place::Remote(shown)) = self.place(Side::Remote, cx) else {
            return None;
        };
        let picked = self.selection(cx).and_then(|(side, _, entries)| {
            let [entry] = entries.as_slice() else {
                return None;
            };
            let folder = side == Side::Remote && entry.kind == EntryKind::Folder;
            folder.then(|| shown.join(&entry.name)).flatten()
        });
        Some(picked.unwrap_or(shown))
    }

    pub(super) fn open_terminal_here(&self, cx: &mut Context<Self>) {
        if let Some(folder) = self.terminal_folder(cx) {
            cx.emit(FilesEvent::TerminalHere(folder));
        }
    }
}

//! Paths and commands that go to the clipboard.

use gpui_kit::{App, ClipboardItem, Context};
use sluice_core::{EntryKind, Links, Protocol, path_lines, route, scp_command};

use super::{Files, side::Side};
use crate::{model::Place, strings};

impl Files {
    /// The full paths of what is selected in the active column, or of its folder.
    fn paths(&self, cx: &App) -> Vec<String> {
        let column = self.column(self.active, cx);
        let column = column.read(cx);
        let Some(folder) = column.place() else {
            return Vec::new();
        };
        let selection = column.selection();
        if selection.is_empty() {
            return vec![folder.text()];
        }
        selection
            .iter()
            .filter_map(|entry| folder.child(&entry.name))
            .map(|place| place.text())
            .collect()
    }

    pub(super) fn copy_paths(&mut self, cx: &mut Context<Self>) {
        let paths = self.paths(cx);
        let Some(text) = path_lines(&paths) else {
            return self.say(strings::NOT_COPIED, None, cx);
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        if paths.len() == 1 {
            self.say(strings::PATH_COPIED, Some(text.into()), cx);
        } else {
            self.say(strings::paths_copied(paths.len()), None, cx);
        }
    }

    /// Whether the server on screen is reached with SFTP, so that scp can reach it, too.
    pub(super) fn speaks_sftp(&self, cx: &App) -> bool {
        self.connection(cx)
            .is_some_and(|(server, _)| server.protocol == Protocol::Sftp)
    }

    /// The command for the one selected server entry, if there can be one.
    pub(super) fn scp(&self, cx: &App) -> Option<String> {
        let (server, _) = self.connection(cx)?;
        let column = self.column(Side::Remote, cx);
        let column = column.read(cx);
        let Some(Place::Remote(folder)) = column.place() else {
            return None;
        };
        let selection = column.selection();
        let [entry] = selection.as_slice() else {
            return None;
        };
        let path = folder.join(&entry.name)?;
        let saved = self.catalog.read(cx).servers();
        let way = route(saved, &server).ok()?;
        scp_command(&way, &path, entry.kind == EntryKind::Folder)
    }

    /// The web address of the first picked entry of the active column, or of its folder,
    /// if the pair around it has one.
    pub(super) fn web_address(&self, cx: &App) -> Option<String> {
        let (server, _) = self.connection(cx)?;
        let column = self.column(self.active, cx);
        let column = column.read(cx);
        let folder = column.place()?;
        let place = match column.selection().first() {
            Some(entry) => folder.child(&entry.name)?,
            None => folder.clone(),
        };
        let links = Links::of(&server);
        match place {
            Place::Local(path) => links.web_for_local(&path),
            Place::Remote(path) => links.web_for_remote(&path),
        }
    }

    pub(super) fn copy_web(&mut self, cx: &mut Context<Self>) {
        let Some(address) = self.web_address(cx) else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(address.clone()));
        self.say(strings::WEB_COPIED, Some(address.into()), cx);
    }

    pub(super) fn copy_scp(&mut self, cx: &mut Context<Self>) {
        let Some(command) = self.scp(cx) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(command.clone()));
        self.say(strings::SCP_COPIED, Some(command.into()), cx);
    }
}

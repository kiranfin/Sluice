//! The tabs of the editor, and what they and the lines around them say about each file.

use gpui_kit::{AnyElement, App, Context, SharedString};
use sluice_core::{FileKind, TabFile, tab_names};

use super::EditorView;
use crate::{
    components::{FILE_TABS, TabActions, TabItem, TabSign, tab_strip},
    model::{Edit, EditState},
    strings,
};

impl EditorView {
    /// The files in the order of their tabs, with what each tab is called.
    pub(super) fn titles(&self, cx: &App) -> Vec<(u64, String)> {
        let edits = self.edits.read(cx);
        let open = self.open.iter();
        let edits: Vec<&Edit> = open.filter_map(|open| edits.item(open.id)).collect();
        let folders: Vec<_> = edits.iter().map(|edit| edit.remote.parent()).collect();
        let files: Vec<TabFile> = edits
            .iter()
            .zip(&folders)
            .map(|(edit, folder)| TabFile {
                name: edit.name(),
                folder: folder.as_ref().map_or("/", |folder| folder.as_str()),
                server: &edit.server_name,
            })
            .collect();
        let names = tab_names(&files);
        edits.iter().map(|edit| edit.id).zip(names).collect()
    }

    /// Whether the file is on a server that is marked as live.
    pub(super) fn is_live(&self, edit: &Edit, cx: &App) -> bool {
        let server = self.catalog.read(cx).server(&edit.server);
        server.is_some_and(|server| server.production)
    }

    pub(super) fn tabs(&self, cx: &Context<Self>) -> AnyElement {
        let titles = self.titles(cx);
        let ids: Vec<u64> = titles.iter().map(|(id, _)| *id).collect();
        let items = titles
            .into_iter()
            .filter_map(|(id, title)| self.tab_item(id, title, cx))
            .collect();
        let (shown, closed) = (ids.clone(), ids);
        let (show, close) = (cx.entity(), cx.entity());
        let actions = TabActions {
            show: Box::new(move |index, window, cx| {
                if let Some(&id) = shown.get(index) {
                    show.update(cx, |this, cx| {
                        this.turn_to(id, cx);
                        // The click has taken it, also on the tab already in front.
                        this.take_keyboard(window, cx);
                    });
                }
            }),
            close: Box::new(move |index, window, cx| {
                if let Some(&id) = closed.get(index) {
                    close.update(cx, |this, cx| this.close(id, window, cx));
                }
            }),
            // The files have no menu of their own.
            menu: Box::new(|_, _, _, _| {}),
            close_label: strings::CLOSE_FILE_TIP.into(),
        };
        tab_strip(&FILE_TABS, items, &self.strip, actions, cx)
    }

    fn tab_item(&self, id: u64, title: String, cx: &App) -> Option<TabItem> {
        let edit = self.edits.read(cx).item(id)?;
        let (sign, word) = self.sign(edit);
        let production = self.is_live(edit, cx);
        let state = format!("{}, {word}", place(edit));
        let state = if production {
            strings::live_name(&state)
        } else {
            state
        };
        Some(TabItem {
            production,
            label: SharedString::from(title),
            number: None,
            sign,
            state: state.into(),
            current: self.front == Some(id),
        })
    }

    /// The sign in front of the tab, and the same in words.
    fn sign(&self, edit: &Edit) -> (TabSign, &'static str) {
        let trouble = self
            .file(edit.id)
            .is_some_and(|open| open.trouble.is_some());
        match edit.state {
            EditState::Failed(_) => (TabSign::Trouble, strings::TAB_FAILED),
            EditState::Held => (TabSign::Trouble, strings::TAB_HELD),
            EditState::Conflict(_) | EditState::AwaitsDirect(_) | EditState::AwaitsRoot => {
                (TabSign::Trouble, strings::TAB_ASKS)
            }
            _ if trouble => (TabSign::Trouble, strings::TAB_FAILED),
            EditState::Uploading => (TabSign::Busy, strings::TAB_SENDING),
            EditState::Downloading => (TabSign::Loading, strings::TAB_LOADING),
            _ if self.is_dirty(edit.id) => (TabSign::Unsaved, strings::TAB_UNSAVED),
            _ => {
                let kind = FileKind::of(edit.name(), false);
                (TabSign::File(kind), strings::TAB_SAVED)
            }
        }
    }
}

/// The server and the folder of the file.
pub(super) fn place(edit: &Edit) -> String {
    match edit.remote.parent() {
        Some(folder) => format!("{}, {}", edit.server_name, folder.as_str()),
        None => edit.server_name.clone(),
    }
}

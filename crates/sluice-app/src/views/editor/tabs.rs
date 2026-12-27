//! The tabs of the editor, and what they and the lines around them say about each file.

use gpui_kit::{AnyElement, App, Context, SharedString};
use sluice_core::{FileKind, TabFile, tab_names};

use super::EditorView;
use crate::{
    components::{FILE_TABS, TabActions, TabItem, TabSign, tab_strip},
    model::{Doc, EditState, Page},
    strings,
};

impl EditorView {
    /// The files in the order of their tabs, with what each tab is called.
    pub(super) fn titles(&self, cx: &App) -> Vec<(u64, String)> {
        let edits = self.edits.read(cx);
        let open = self.open.iter();
        let docs: Vec<Doc> = open.filter_map(|open| edits.doc(open.id)).collect();
        let folders: Vec<String> = docs.iter().map(|doc| doc.folder()).collect();
        let files: Vec<TabFile> = docs
            .iter()
            .zip(&folders)
            .map(|(doc, folder)| TabFile {
                name: doc.name(),
                folder,
                server: doc.origin(),
            })
            .collect();
        let names = tab_names(&files);
        docs.iter().map(|doc| doc.id()).zip(names).collect()
    }

    /// Whether the file is on a server that is marked as live.
    pub(super) fn is_live(&self, doc: Doc, cx: &App) -> bool {
        let server = doc.server().and_then(|id| self.catalog.read(cx).server(id));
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
        let moved = cx.entity();
        let actions = TabActions {
            move_to: Box::new(move |from, to, _, cx| {
                moved.update(cx, |this, cx| this.move_tab(from, to, cx));
            }),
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
        let doc = self.edits.read(cx).doc(id)?;
        let (sign, word) = self.sign(doc);
        let production = self.is_live(doc, cx);
        let state = format!("{}, {word}", doc.place());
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
    fn sign(&self, doc: Doc) -> (TabSign, &'static str) {
        let trouble = self
            .file(doc.id())
            .is_some_and(|open| open.trouble.is_some());
        let stuck = match doc {
            Doc::Server(edit) => match edit.state {
                EditState::Failed(_) => Some(strings::TAB_FAILED),
                EditState::Held => Some(strings::TAB_HELD),
                EditState::Conflict(_) | EditState::AwaitsDirect(_) | EditState::AwaitsRoot => {
                    Some(strings::TAB_ASKS)
                }
                _ => None,
            },
            Doc::Local(edit) if edit.failed().is_some() => Some(strings::TAB_NOT_SAVED),
            Doc::Local(edit) => edit.outside().map(|_| strings::TAB_CHANGED_OUTSIDE),
        };
        let loading = matches!(doc.page(), Some(Page::Loading));
        match stuck {
            Some(word) => (TabSign::Trouble, word.get()),
            None if trouble => (TabSign::Trouble, strings::TAB_FAILED.get()),
            None if doc.is_sending() && matches!(doc, Doc::Server(_)) => {
                (TabSign::Busy, strings::TAB_SENDING.get())
            }
            None if loading => (TabSign::Loading, strings::TAB_LOADING.get()),
            None if self.is_dirty(doc.id()) => (TabSign::Unsaved, strings::TAB_UNSAVED.get()),
            None => {
                let kind = FileKind::of(doc.name(), false);
                (TabSign::File(kind), strings::TAB_SAVED.get())
            }
        }
    }
}

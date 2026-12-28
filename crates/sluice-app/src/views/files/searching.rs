//! The search on the server: opening it for a folder and doing what it asks for.

use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement as _, Subscription, Window,
};
use sluice_core::{EntryKind, RemotePath, ServerProfile};

use super::{Cover, Files, side::Side};
use crate::{
    model::Place,
    views::server_search::{SearchPlace, ServerSearchEvent, ServerSearchView},
};

/// The last search of the tab, on screen or not.
pub(super) struct ServerSearch {
    view: Entity<ServerSearchView>,
    _events: Subscription,
}

impl Files {
    /// Whether the search lies over the page.
    pub(crate) fn is_searching(&self, cx: &App) -> bool {
        self.search
            .as_ref()
            .is_some_and(|search| search.view.read(cx).is_shown())
    }

    /// The view of the search while it is on screen. Also gives the keyboard back to the
    /// columns once it is gone.
    pub(crate) fn server_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.is_searching(cx) {
            self.uncovered(Cover::Search, window, cx);
            return None;
        }
        let search = self.search.as_ref()?;
        Some(search.view.clone().into_any_element())
    }

    /// The folder a search would start in: the one selected folder, else the one on screen.
    pub(super) fn search_folder(&self, cx: &App) -> Option<RemotePath> {
        self.connection(cx)?;
        let column = self.column(Side::Remote, cx);
        let column = column.read(cx);
        let Place::Remote(folder) = column.place()? else {
            return None;
        };
        match column.selection().as_slice() {
            [one] if one.kind == EntryKind::Folder => folder.join(&one.name),
            _ => Some(folder.clone()),
        }
    }

    /// Opens the search, with what it found before if the folder is still the same.
    pub(super) fn start_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(folder), Some((server, _))) = (self.search_folder(cx), self.connection(cx))
        else {
            return;
        };
        let place = SearchPlace {
            server: server.id.clone(),
            folder: folder.clone(),
        };
        let kept = self.search.as_ref().map(|search| &search.view);
        let view = if let Some(view) = kept.filter(|view| view.read(cx).is_for(&place)) {
            view.clone()
        } else {
            self.new_search(&server, folder, window, cx)
        };
        self.note = None;
        self.covered = Some(Cover::Search);
        view.update(cx, |view, cx| view.show(window, cx));
        cx.notify();
    }

    fn new_search(
        &mut self,
        server: &ServerProfile,
        folder: RemotePath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<ServerSearchView> {
        let session = self.session.clone();
        let view = cx.new(|cx| ServerSearchView::new(session, server, folder, window, cx));
        let events = cx.subscribe_in(&view, window, |this, _, event, window, cx| {
            this.searched(event, window, cx);
        });
        self.search = Some(ServerSearch {
            view: view.clone(),
            _events: events,
        });
        view
    }

    fn searched(&mut self, event: &ServerSearchEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            ServerSearchEvent::Close => {}
            ServerSearchEvent::Reveal(path) => self.show_in_folder(path, window, cx),
            ServerSearchEvent::OpenLine(path, line) => self.open_at_line(path.clone(), *line, cx),
        }
        cx.notify();
    }

    /// Goes to the folder of a found file or folder and selects it there.
    fn show_in_folder(&mut self, path: &RemotePath, window: &mut Window, cx: &mut Context<Self>) {
        let Some(parent) = path.parent() else {
            return;
        };
        let name = path.name().to_owned();
        self.column(Side::Remote, cx).update(cx, |column, cx| {
            column.show_and_reveal(Place::Remote(parent), name, cx);
        });
        self.activate(Side::Remote, cx);
        self.take_keyboard(window, cx);
    }

    /// Edits a found file, at the line that holds the text.
    fn open_at_line(&mut self, path: RemotePath, line: u64, cx: &mut Context<Self>) {
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let listing = path.parent().map(|parent| files.list(parent));
        let edits = self.edits.clone();
        cx.spawn(async move |_, cx| {
            // The size decides whether the editor takes the file. Without it, the download
            // tries and says what is wrong.
            let entries = match listing {
                Some(listing) => listing.await,
                None => Ok(Vec::new()),
            };
            let size = match entries {
                Ok(entries) => entries
                    .iter()
                    .find(|entry| entry.name == path.name())
                    .map_or(0, |entry| entry.size),
                Err(error) => {
                    tracing::warn!(%error, "the size of a found file is not known");
                    0
                }
            };
            edits.update(cx, |edits, cx| {
                let owner = (server.id.clone(), server.name);
                edits.open(owner, files, path.clone(), size, cx);
                edits.jump_to(&server.id, &path, line);
            });
        })
        .detach();
    }
}

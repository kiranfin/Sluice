//! One file list: where it looks, what it found and what is selected.

use std::{path::PathBuf, rc::Rc, sync::Arc};

use gpui_kit::{Context, Entity, SharedString, UniformListScrollHandle};
use sluice_core::{Entry, EntryKind, RemotePath, SortKey, list_folder, visible};
use sluice_remote::RemoteFs;

use super::Catalog;
use crate::strings;

/// A folder of this PC or of the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// On this PC.
    Local(PathBuf),
    /// On the server.
    Remote(RemotePath),
}

impl Place {
    fn child(&self, name: &str) -> Option<Self> {
        match self {
            Self::Local(folder) => Some(Self::Local(folder.join(name))),
            Self::Remote(folder) => folder.join(name).map(Self::Remote),
        }
    }

    fn parent(&self) -> Option<Self> {
        match self {
            Self::Local(folder) => folder.parent().map(|up| Self::Local(up.to_owned())),
            Self::Remote(folder) => folder.parent().map(Self::Remote),
        }
    }
}

/// Where a column reads from.
#[derive(Clone)]
pub enum Source {
    /// The disks of this PC.
    Local,
    /// A connected server.
    Remote(Arc<dyn RemoteFs>),
}

/// State of the listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    /// Nothing to show, for example before a connection.
    Idle,
    /// Asked, not yet answered.
    Loading,
    /// The entries are current.
    Ready,
    /// The folder could not be read; the text is for the user.
    Failed(SharedString),
}

/// The model of one column.
pub struct Column {
    catalog: Entity<Catalog>,
    source: Source,
    place: Option<Place>,
    listing: Listing,
    entries: Vec<Entry>,
    shown: Rc<Vec<Entry>>,
    selected: Option<String>,
    request: u64,
    /// Scroll position of the list.
    pub scroll: UniformListScrollHandle,
}

impl Column {
    /// An empty column that reads from this PC until told otherwise.
    #[must_use]
    pub fn new(catalog: Entity<Catalog>, cx: &mut Context<Self>) -> Self {
        cx.observe(&catalog, |this, _, cx| this.arrange(cx))
            .detach();
        Self {
            catalog,
            source: Source::Local,
            place: None,
            listing: Listing::Idle,
            entries: Vec::new(),
            shown: Rc::default(),
            selected: None,
            request: 0,
            scroll: UniformListScrollHandle::new(),
        }
    }

    /// Whether this is the server side.
    #[must_use]
    pub fn is_remote(&self) -> bool {
        matches!(self.source, Source::Remote(_))
    }

    /// The folder on screen.
    #[must_use]
    pub fn place(&self) -> Option<&Place> {
        self.place.as_ref()
    }

    /// State of the listing.
    #[must_use]
    pub fn listing(&self) -> &Listing {
        &self.listing
    }

    /// What the list shows, sorted and filtered.
    #[must_use]
    pub fn shown(&self) -> Rc<Vec<Entry>> {
        Rc::clone(&self.shown)
    }

    /// Name of the selected entry.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Selects one entry by name.
    pub fn select(&mut self, name: &str, cx: &mut Context<Self>) {
        self.selected = Some(name.to_owned());
        cx.notify();
    }

    /// Shows `place`, read from `source`.
    pub fn show(&mut self, source: Source, place: Place, cx: &mut Context<Self>) {
        self.source = source;
        self.open(place, cx);
    }

    /// Forgets everything, for a column whose server is gone.
    pub fn clear(&mut self, listing: Listing, cx: &mut Context<Self>) {
        self.request += 1;
        self.place = None;
        self.entries.clear();
        self.listing = listing;
        self.arrange(cx);
    }

    /// Opens the folder `name` of the current folder; files are left alone for now.
    pub fn enter(&mut self, name: &str, cx: &mut Context<Self>) {
        let is_folder = self
            .shown
            .iter()
            .any(|entry| entry.name == name && entry.kind == EntryKind::Folder);
        let child = self.place.as_ref().and_then(|place| place.child(name));
        if let Some(child) = child.filter(|_| is_folder) {
            self.open(child, cx);
        }
    }

    /// Goes to the folder above.
    pub fn up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.place.as_ref().and_then(Place::parent) {
            self.open(parent, cx);
        }
    }

    /// Reads the current folder again.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(place) = self.place.clone() {
            self.open(place, cx);
        }
    }

    /// Reads `place` and shows it once it arrives.
    pub fn open(&mut self, place: Place, cx: &mut Context<Self>) {
        self.request += 1;
        let request = self.request;
        self.place = Some(place.clone());
        self.listing = Listing::Loading;
        self.entries.clear();
        self.selected = None;
        self.scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.arrange(cx);
        let found = self.read(place, cx);
        cx.spawn(async move |this, cx| {
            let found = found.await;
            // The column is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.receive(request, found, cx))
                .ok();
        })
        .detach();
    }

    fn read(
        &self,
        place: Place,
        cx: &Context<Self>,
    ) -> gpui_kit::Task<Result<Vec<Entry>, SharedString>> {
        let source = self.source.clone();
        cx.background_executor().spawn(async move {
            match (source, place) {
                (Source::Local, Place::Local(folder)) => {
                    list_folder(&folder).map_err(|error| strings::local_error(&error))
                }
                (Source::Remote(files), Place::Remote(folder)) => files
                    .list(folder)
                    .await
                    .map_err(|error| strings::remote_error(&error)),
                _ => Err(strings::FOLDER_FAILED.into()),
            }
        })
    }

    fn receive(
        &mut self,
        request: u64,
        found: Result<Vec<Entry>, SharedString>,
        cx: &mut Context<Self>,
    ) {
        if request != self.request {
            return;
        }
        match found {
            Ok(entries) => {
                self.entries = entries;
                self.listing = Listing::Ready;
            }
            Err(message) => self.listing = Listing::Failed(message),
        }
        self.arrange(cx);
    }

    /// The sort order this column uses.
    #[must_use]
    pub fn sort(&self, cx: &gpui_kit::App) -> sluice_core::SortOrder {
        let settings = self.catalog.read(cx).settings();
        if self.is_remote() {
            settings.remote_sort
        } else {
            settings.local_sort
        }
    }

    /// Sorts by `key`, or turns the order around.
    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        let order = self.sort(cx).clicked(key);
        let remote = self.is_remote();
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(
                |settings| {
                    if remote {
                        settings.remote_sort = order;
                    } else {
                        settings.local_sort = order;
                    }
                },
                cx,
            );
        });
    }

    fn arrange(&mut self, cx: &mut Context<Self>) {
        let show_hidden = self.catalog.read(cx).settings().show_hidden;
        self.shown = Rc::new(visible(&self.entries, show_hidden, self.sort(cx)));
        cx.notify();
    }
}

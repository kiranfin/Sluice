//! One file list: where it looks, what it found and what is selected.

use std::{collections::HashMap, rc::Rc};

use gpui_kit::{Context, Entity, EventEmitter, UniformListScrollHandle};
use sluice_core::{Entry, EntryKind, Mark, SortKey, SortOrder, visible};

use super::{
    Catalog,
    place::{Found, Listing, Place, Source, read},
    selection::{Pick, Selection},
};

/// What the user did in a column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnEvent {
    /// Went to another folder; `from` is where they were.
    Navigated {
        /// The folder before.
        from: Option<Place>,
    },
    /// Selected or deselected something.
    Selected,
}

/// The model of one column.
pub struct Column {
    catalog: Entity<Catalog>,
    source: Source,
    place: Option<Place>,
    listing: Listing,
    entries: Vec<Entry>,
    shown: Rc<Vec<Entry>>,
    selected: Selection,
    marks: Rc<HashMap<String, Mark>>,
    request: u64,
    /// Scroll position of the list.
    pub scroll: UniformListScrollHandle,
}

impl EventEmitter<ColumnEvent> for Column {}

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
            selected: Selection::default(),
            marks: Rc::default(),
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

    /// Everything in the folder, hidden entries included.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Whether the entry of that name is selected.
    #[must_use]
    pub fn is_selected(&self, name: &str) -> bool {
        self.selected.contains(name)
    }

    /// The selected entries in the order they are shown.
    #[must_use]
    pub fn selection(&self) -> Vec<Entry> {
        self.shown
            .iter()
            .filter(|entry| self.selected.contains(&entry.name))
            .cloned()
            .collect()
    }

    /// How an entry differs from the server.
    #[must_use]
    pub fn mark(&self, name: &str) -> Option<Mark> {
        self.marks.get(name).copied()
    }

    /// Shows the result of a comparison.
    pub fn set_marks(&mut self, marks: HashMap<String, Mark>, cx: &mut Context<Self>) {
        if *self.marks != marks {
            self.marks = Rc::new(marks);
            cx.notify();
        }
    }

    /// Changes the selection by a click on `name`.
    pub fn pick(&mut self, name: &str, how: Pick, cx: &mut Context<Self>) {
        self.selected.pick(name, how, &self.shown);
        cx.emit(ColumnEvent::Selected);
        cx.notify();
    }

    /// Selects the entry below or above and scrolls to it.
    pub fn step(&mut self, down: bool, extend: bool, cx: &mut Context<Self>) {
        if let Some(index) = self.selected.step(down, extend, &self.shown) {
            self.scroll
                .scroll_to_item(index, gpui_kit::ScrollStrategy::Nearest);
            cx.emit(ColumnEvent::Selected);
            cx.notify();
        }
    }

    /// Selects everything on screen.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selected.all(&self.shown);
        cx.emit(ColumnEvent::Selected);
        cx.notify();
    }

    /// Selects nothing.
    pub fn deselect(&mut self, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            self.selected.clear();
            cx.notify();
        }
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
        self.selected.clear();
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
            self.navigate(child, cx);
        }
    }

    /// Goes to the folder above.
    pub fn up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.place.as_ref().and_then(Place::parent) {
            self.navigate(parent, cx);
        }
    }

    /// Goes to `place` because the user asked for it.
    pub fn navigate(&mut self, place: Place, cx: &mut Context<Self>) {
        let from = self.place.clone();
        self.open(place, cx);
        cx.emit(ColumnEvent::Navigated { from });
    }

    /// Reads `place` and shows it once it arrives.
    pub fn open(&mut self, place: Place, cx: &mut Context<Self>) {
        self.place = Some(place);
        self.listing = Listing::Loading;
        self.entries.clear();
        self.selected.clear();
        self.scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.arrange(cx);
        self.fetch(cx);
    }

    /// Reads the folder again, keeping what is on screen until the answer is there.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.listing != Listing::Idle {
            self.fetch(cx);
        }
    }

    fn fetch(&mut self, cx: &mut Context<Self>) {
        let Some(place) = self.place.clone() else {
            return;
        };
        self.request += 1;
        let request = self.request;
        let found = cx
            .background_executor()
            .spawn(read(self.source.clone(), place));
        cx.spawn(async move |this, cx| {
            let found = found.await;
            // The column is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.receive(request, found, cx))
                .ok();
        })
        .detach();
    }

    fn receive(&mut self, request: u64, found: Found, cx: &mut Context<Self>) {
        if request != self.request {
            return;
        }
        match found {
            Ok(entries) => {
                self.selected.retain(&entries);
                self.entries = entries;
                self.listing = Listing::Ready;
            }
            Err(listing) => {
                self.entries.clear();
                self.selected.clear();
                self.listing = listing;
            }
        }
        self.arrange(cx);
    }

    /// The sort order this column uses.
    #[must_use]
    pub fn sort(&self, cx: &gpui_kit::App) -> SortOrder {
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
        // What cannot be seen cannot be deleted or copied either.
        self.selected.retain(&self.shown);
        cx.notify();
    }
}

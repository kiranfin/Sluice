//! One file list: where it looks, what it found and what is selected.

mod listing;
mod order;

use std::{collections::HashMap, rc::Rc};

use gpui_kit::{Context, Entity, EventEmitter, SharedString, UniformListScrollHandle};
use sluice_core::{Entry, Mark, SortOrder};

use super::{
    Catalog,
    place::{Listing, Place, Source},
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
    /// A typed folder cannot be opened.
    Unopened {
        /// The folder that was typed.
        place: Place,
        /// Why it cannot be read; `None` if there is no such folder.
        reason: Option<SharedString>,
    },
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
    /// Counts the reads of the folder on screen, so that only the latest answer counts.
    request: u64,
    /// The same for typed folders, which are read before the list changes.
    typed: u64,
    /// Whether hidden entries were listed and in which order, the last time.
    arranged: (bool, SortOrder),
    /// Scroll position of the list.
    pub scroll: UniformListScrollHandle,
}

impl EventEmitter<ColumnEvent> for Column {}

impl Column {
    /// An empty column that reads from this PC until told otherwise.
    #[must_use]
    pub fn new(catalog: Entity<Catalog>, cx: &mut Context<Self>) -> Self {
        cx.observe(&catalog, |this, _, cx| this.follow_settings(cx))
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
            typed: 0,
            arranged: (false, SortOrder::default()),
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

    /// Changes the selection by a click on `name`.
    pub fn pick(&mut self, name: &str, how: Pick, cx: &mut Context<Self>) {
        self.selected.pick(name, how, &self.shown);
        cx.emit(ColumnEvent::Selected);
        cx.notify();
    }

    /// Selects only `name` and scrolls to it, if the list still shows it.
    pub fn reveal(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(index) = self.shown.iter().position(|entry| entry.name == name) else {
            return;
        };
        self.scroll
            .scroll_to_item(index, gpui_kit::ScrollStrategy::Center);
        self.pick(name, Pick::Only, cx);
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
}

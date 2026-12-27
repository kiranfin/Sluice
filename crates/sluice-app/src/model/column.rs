//! One file list: where it looks, what it found and what is selected.

mod filter;
mod listing;
mod order;
mod travel;

use std::{collections::HashMap, rc::Rc, time::Instant};

use gpui_kit::{Context, Entity, EventEmitter, SharedString, Task, UniformListScrollHandle};
use sluice_core::{Entry, History, Mark, SortOrder, TypeAhead, Way};

use super::{
    Catalog,
    place::{Listing, Place, Source},
    selection::{Pick, Selection},
};

pub use order::Differing;
pub use travel::Origin as ColumnOrigin;

/// What the user did in a column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnEvent {
    /// Selected or deselected something.
    Selected,
    /// What was to be shown is a hidden entry, which the list leaves out.
    NotShown(String),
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
    /// The entries without the hidden ones, in order.
    listed: Rc<Vec<Entry>>,
    /// Of those, what the filter keeps.
    shown: Rc<Vec<Entry>>,
    /// What is typed into the filter, while its field is open.
    filter: Option<String>,
    selected: Selection,
    marks: Rc<HashMap<String, Mark>>,
    revision: u64,
    differing: Differing,
    /// Counts the reads of the folder on screen, so that only the latest answer counts.
    request: u64,
    /// Runs until a read has taken long enough to offer to stop waiting.
    waiting: Option<Task<()>>,
    slow: bool,
    /// The same for typed folders, which are read before the list changes.
    typed: u64,
    /// The folders before and after the one on screen.
    history: History<travel::Step>,
    /// The way and the number of steps that are being read.
    travelling: Option<(Way, usize)>,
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
            listed: Rc::default(),
            shown: Rc::default(),
            filter: None,
            selected: Selection::default(),
            marks: Rc::default(),
            revision: 0,
            differing: Differing::default(),
            request: 0,
            waiting: None,
            slow: false,
            typed: 0,
            history: History::default(),
            travelling: None,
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

    /// Whether the folder has not answered for so long that waiting can be stopped.
    #[must_use]
    pub fn is_slow(&self) -> bool {
        self.slow
    }

    /// What the list shows, sorted and filtered. Only this can be selected.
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
    pub fn selection(&self) -> Rc<Vec<Entry>> {
        self.selected.entries(&self.shown)
    }

    /// Goes up whenever what is listed changes, not when it is only selected or filtered.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// What of the list differs from the other side.
    #[must_use]
    pub fn differing(&self) -> Differing {
        self.differing
    }

    /// The selection as it is now, to build on or to come back to.
    #[must_use]
    pub fn held_selection(&self) -> Selection {
        self.selected.clone()
    }

    /// Puts another selection in place, such as what a frame makes of one.
    pub fn set_selection(&mut self, selected: Selection, cx: &mut Context<Self>) {
        if self.selected != selected {
            self.selected = selected;
            cx.emit(ColumnEvent::Selected);
            cx.notify();
        }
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

    /// Selects only `name` and scrolls to it. A filter that hides it gives way.
    pub fn reveal(&mut self, name: &str, cx: &mut Context<Self>) {
        self.keep_in_sight(name, cx);
        if let Some(index) = self.shown.iter().position(|entry| entry.name == name) {
            self.show_row(index, gpui_kit::ScrollStrategy::Center, cx);
        }
    }

    /// Goes to what has been typed into the list; `false` if no name starts so.
    pub fn jump(
        &mut self,
        ahead: &mut TypeAhead,
        text: &str,
        now: Instant,
        cx: &mut Context<Self>,
    ) -> bool {
        let names = self.shown.iter().map(|entry| entry.name.as_str());
        let current = self.selected.position(&self.shown);
        let found = ahead.press(text, now, names, current);
        if let Some(index) = found {
            self.show_row(index, gpui_kit::ScrollStrategy::Nearest, cx);
        }
        found.is_some()
    }

    fn show_row(&mut self, index: usize, how: gpui_kit::ScrollStrategy, cx: &mut Context<Self>) {
        let Some(name) = self.shown.get(index).map(|entry| entry.name.clone()) else {
            return;
        };
        self.scroll.scroll_to_item(index, how);
        self.pick(&name, Pick::Only, cx);
    }

    /// Keeps an entry selected and in sight under its new name.
    pub fn renamed(&mut self, from: &str, to: &str, cx: &mut Context<Self>) {
        self.keep_in_sight(to, cx);
        self.selected.renamed(from, to);
        cx.notify();
    }

    /// Moves through the list as [`Selection::step`] does and scrolls there.
    pub fn step(&mut self, by: isize, how: Option<Pick>, cx: &mut Context<Self>) {
        if let Some(index) = self.selected.step(by, how, &self.shown) {
            self.scroll
                .scroll_to_item(index, gpui_kit::ScrollStrategy::Nearest);
            cx.emit(ColumnEvent::Selected);
            cx.notify();
        }
    }

    /// The entry the keys are on.
    #[must_use]
    pub fn cursor(&self) -> Option<&str> {
        self.selected.cursor()
    }

    /// Where in the list the keys are.
    #[must_use]
    pub fn cursor_position(&self) -> Option<usize> {
        self.selected.position(&self.shown)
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

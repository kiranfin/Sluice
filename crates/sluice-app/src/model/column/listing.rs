//! Going to folders and reading them.

use std::time::Duration;

use gpui_kit::{Context, Task};
use sluice_core::{Entry, EntryKind};

use super::{
    super::place::{Found, Listing, Place, Source, read},
    Column, ColumnEvent,
    travel::Arrival,
};
use crate::strings;

/// How long a folder is waited for before stopping is offered.
const SLOW: Duration = Duration::from_secs(2);

impl Column {
    /// Shows `place`, read from `source`.
    pub fn show(&mut self, source: Source, place: Place, cx: &mut Context<Self>) {
        self.source = source;
        self.typed += 1;
        self.open(place, cx);
    }

    /// Forgets everything, for a column whose server is gone.
    pub fn clear(&mut self, listing: Listing, cx: &mut Context<Self>) {
        self.request += 1;
        self.typed += 1;
        self.travelling = None;
        self.stop_counting();
        self.place = None;
        self.filter = None;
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
            self.open(child, cx);
        }
    }

    /// Goes to the folder above.
    pub fn up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.place.as_ref().and_then(Place::parent) {
            self.open(parent, cx);
        }
    }

    /// Goes to a folder somebody typed. It may not exist, so the list only changes once
    /// it could be read.
    pub fn go_to(&mut self, place: Place, cx: &mut Context<Self>) {
        self.visit(place, Arrival::Visit(None), cx);
    }

    /// Goes to `place` and selects `name` there, at once if it is on screen already.
    pub fn show_and_reveal(&mut self, place: Place, name: String, cx: &mut Context<Self>) {
        if self.place.as_ref() == Some(&place) && self.listing == Listing::Ready {
            self.reveal_or_tell(name, cx);
        } else {
            self.visit(place, Arrival::Visit(Some(name)), cx);
        }
    }

    /// Reads the folder again and selects `name`, which has just appeared in it.
    pub fn read_and_reveal(&mut self, name: String, cx: &mut Context<Self>) {
        if let Some(place) = self.place.clone() {
            self.visit(place, Arrival::Visit(Some(name)), cx);
        }
    }

    pub(super) fn reveal_or_tell(&mut self, name: String, cx: &mut Context<Self>) {
        self.reveal(&name, cx);
        let left_out =
            !self.selected.contains(&name) && self.entries.iter().any(|entry| entry.name == name);
        if left_out {
            cx.emit(ColumnEvent::NotShown(name));
        }
    }

    /// Reads `place` and only shows it once that worked.
    pub(super) fn visit(&mut self, place: Place, how: Arrival, cx: &mut Context<Self>) {
        self.typed += 1;
        let (typed, before) = (self.typed, self.place.clone());
        let found = cx
            .background_executor()
            .spawn(read(self.source.clone(), place.clone()));
        cx.spawn(async move |this, cx| {
            let found = found.await;
            // The column is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                // The user has gone elsewhere in the meantime.
                if typed != this.typed || before != this.place {
                    return;
                }
                match found {
                    Ok(entries) => this.arrive(place, entries, how, cx),
                    Err(listing) => this.unopened(place, listing, how, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    /// Reads `place` and shows it once it arrives.
    pub fn open(&mut self, place: Place, cx: &mut Context<Self>) {
        self.record(&place);
        self.settle_on(place, Listing::Loading, Vec::new(), cx);
        self.fetch(cx);
    }

    /// Puts `place` on screen as it is known so far.
    pub(super) fn settle_on(
        &mut self,
        place: Place,
        listing: Listing,
        entries: Vec<Entry>,
        cx: &mut Context<Self>,
    ) {
        self.leave_for(&place);
        self.place = Some(place);
        self.travelling = None;
        self.selected.clear();
        self.scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.entries = entries;
        self.listing = listing;
        self.arrange(cx);
    }

    /// Another folder starts without the filter of this one.
    fn leave_for(&mut self, place: &Place) {
        if self.place.as_ref() != Some(place) {
            self.filter = None;
        }
    }

    /// Reads the folder again, keeping what is on screen until the answer is there.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.listing == Listing::Idle {
            return;
        }
        // Another try after an error waits like the first one.
        if matches!(self.listing, Listing::Failed(_) | Listing::Lost(_)) {
            self.listing = Listing::Loading;
            self.arrange(cx);
        }
        self.fetch(cx);
    }

    /// Stops waiting for the folder. An answer that still comes is ignored.
    pub fn give_up(&mut self, cx: &mut Context<Self>) {
        if self.listing != Listing::Loading {
            return;
        }
        self.request += 1;
        self.stop_counting();
        self.listing = Listing::Failed(strings::GIVEN_UP.get().into());
        self.arrange(cx);
    }

    fn stop_counting(&mut self) {
        self.waiting = None;
        self.slow = false;
    }

    fn count_wait(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SLOW).await;
            let slow = |this: &mut Self, cx: &mut Context<Self>| {
                this.slow = true;
                cx.notify();
            };
            // The column is gone when the window closes; then nobody waits for this.
            this.update(cx, slow).ok();
        })
    }

    pub(super) fn fetch(&mut self, cx: &mut Context<Self>) {
        let Some(place) = self.place.clone() else {
            return;
        };
        self.request += 1;
        let request = self.request;
        self.stop_counting();
        if self.listing == Listing::Loading {
            self.waiting = Some(Self::count_wait(cx));
        }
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
        self.stop_counting();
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
}

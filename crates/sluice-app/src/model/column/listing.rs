//! Going to folders and reading them.

use gpui_kit::Context;
use sluice_core::{Entry, EntryKind};

use super::{
    super::place::{Found, Listing, Place, Source, read},
    Column, ColumnEvent,
};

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
        self.visit(place, None, cx);
    }

    /// Goes to `place` and selects `name` there, at once if it is on screen already.
    pub fn show_and_reveal(&mut self, place: Place, name: String, cx: &mut Context<Self>) {
        if self.place.as_ref() == Some(&place) && self.listing == Listing::Ready {
            self.reveal_or_tell(name, cx);
        } else {
            self.visit(place, Some(name), cx);
        }
    }

    /// Reads the folder again and selects `name`, which has just appeared in it.
    pub fn read_and_reveal(&mut self, name: String, cx: &mut Context<Self>) {
        if let Some(place) = self.place.clone() {
            self.visit(place, Some(name), cx);
        }
    }

    fn reveal_or_tell(&mut self, name: String, cx: &mut Context<Self>) {
        self.reveal(&name, cx);
        let left_out =
            !self.selected.contains(&name) && self.entries.iter().any(|entry| entry.name == name);
        if left_out {
            cx.emit(ColumnEvent::NotShown(name));
        }
    }

    fn visit(&mut self, place: Place, wanted: Option<String>, cx: &mut Context<Self>) {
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
                    Ok(entries) => {
                        this.arrive(place, entries, cx);
                        if let Some(name) = wanted {
                            this.reveal_or_tell(name, cx);
                        }
                    }
                    Err(listing) => {
                        let reason = match listing {
                            Listing::Failed(reason) | Listing::Lost(reason) => Some(reason),
                            _ => None,
                        };
                        cx.emit(ColumnEvent::Unopened { place, reason });
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Shows a folder that has already been read.
    fn arrive(&mut self, place: Place, entries: Vec<Entry>, cx: &mut Context<Self>) {
        self.leave_for(&place);
        self.place = Some(place);
        self.request += 1;
        self.selected.clear();
        self.scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.entries = entries;
        self.listing = Listing::Ready;
        self.arrange(cx);
    }

    /// Reads `place` and shows it once it arrives.
    pub fn open(&mut self, place: Place, cx: &mut Context<Self>) {
        self.leave_for(&place);
        self.place = Some(place);
        self.listing = Listing::Loading;
        self.entries.clear();
        self.selected.clear();
        self.scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.arrange(cx);
        self.fetch(cx);
    }

    /// Another folder starts without the filter of this one.
    fn leave_for(&mut self, place: &Place) {
        if self.place.as_ref() != Some(place) {
            self.filter = None;
        }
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
}

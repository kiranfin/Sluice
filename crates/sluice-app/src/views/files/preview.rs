//! The preview of pictures: opening it for a list and doing what it asks for.

use gpui_kit::{AnyElement, App, AppContext as _, Context, Entity, Window};
use sluice_core::{Entry, EntryKind, is_picture, is_vector};

use super::{Cover, Files, side::Side};
use crate::{
    model::Place,
    views::preview::{Gallery, PreviewEvent, PreviewView},
};

fn shows(entry: &Entry) -> bool {
    entry.kind == EntryKind::File && is_picture(&entry.name)
}

impl Files {
    /// The view of the preview, which tells the columns what to select and to do.
    pub(super) fn new_preview(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<PreviewView> {
        let view = cx.new(|cx| PreviewView::new(&self.services, self.session.clone(), cx));
        cx.observe(&view, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&view, window, |this, _, event, _, cx| {
            this.previewed(event, cx);
        })
        .detach();
        view
    }

    /// Whether the preview lies over the page.
    pub(crate) fn is_previewing(&self, cx: &App) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|view| view.read(cx).is_open())
    }

    /// The preview while it is on screen. Also gives the keyboard back to the columns once
    /// it is gone.
    pub(crate) fn preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.is_previewing(cx) {
            self.uncovered(Cover::Preview, window, cx);
            return None;
        }
        self.preview
            .clone()
            .map(gpui_kit::IntoElement::into_any_element)
    }

    /// The picture the preview would start with: the selection has to hold pictures only. A
    /// server needs its connection for that.
    pub(super) fn previewable(&self, cx: &App) -> Option<(Side, Entry)> {
        let (side, place, entries) = self.selection(cx)?;
        if matches!(place, Place::Remote(_)) && self.connection(cx).is_none() {
            return None;
        }
        if !entries.iter().all(shows) {
            return None;
        }
        entries.into_iter().next().map(|first| (side, first))
    }

    /// Whether the one selected file is a picture that is written as text.
    pub(super) fn selects_vector(&self, cx: &App) -> bool {
        let selection = self.selection(cx);
        matches!(selection, Some((.., entries)) if matches!(&entries[..], [one] if is_vector(&one.name)))
    }

    /// Shows the selected picture, with the other ones of its list to page through.
    pub(super) fn show_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((side, first)) = self.previewable(cx) else {
            return;
        };
        let column = self.column(side, cx);
        let column = column.read(cx);
        let Some(place) = column.place().cloned() else {
            return;
        };
        let shown = column.shown();
        let pictures: Vec<Entry> = shown.iter().filter(|entry| shows(entry)).cloned().collect();
        let Some(at) = pictures.iter().position(|entry| entry.name == first.name) else {
            return;
        };
        let server = self.connection(cx).map(|(server, _)| server.name);
        let server = server.unwrap_or_default().into();
        let gallery = Gallery {
            place,
            title: side.name_or(&server),
            pictures,
            at,
        };
        let view = if let Some(view) = &self.preview {
            view.clone()
        } else {
            let view = self.new_preview(window, cx);
            self.preview = Some(view.clone());
            view
        };
        self.covered = Some(Cover::Preview);
        view.update(cx, |view, cx| view.show(gallery, window, cx));
        cx.notify();
    }

    fn previewed(&mut self, event: &PreviewEvent, cx: &mut Context<Self>) {
        let side = self.active;
        match event {
            // So that closing leads to the picture that was looked at last.
            PreviewEvent::Shown(name) => {
                self.column(side, cx)
                    .update(cx, |column, cx| column.reveal(name, cx));
            }
            PreviewEvent::Download(entry) => {
                let Some(Place::Remote(folder)) = self.place(Side::Remote, cx) else {
                    return;
                };
                if let Some(remote) = folder.join(&entry.name) {
                    self.download_file(&remote, entry, cx);
                }
            }
            PreviewEvent::AsText(entry) => {
                // Only this one, also where several pictures were selected.
                self.column(side, cx)
                    .update(cx, |column, cx| column.reveal(&entry.name, cx));
                self.edit_selection(cx);
            }
        }
    }
}

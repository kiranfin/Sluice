//! Getting the picture on screen: fetching it, how far that is, and trying again.

use std::{sync::Arc, time::Duration};

use gpui_kit::{App, Context, ScrollHandle, Task, Window};
use sluice_core::Entry;
use sluice_remote::RemoteError;

use super::{Abort, Gallery, Open, PreviewView, Ready, State};
use crate::model::{Origin, Phase, PictureFile, PictureWork, Place, Refusal, ShownPicture, Unread};

/// How often the progress of a download is drawn.
const PROGRESS: Duration = Duration::from_millis(150);

impl PreviewView {
    pub(super) fn load(&mut self, gallery: Gallery, window: &mut Window, cx: &mut Context<Self>) {
        self.let_go(cx);
        let abort = Abort::default();
        let file = gallery
            .entry()
            .and_then(|entry| self.file(&gallery, entry, cx));
        let remote = matches!(gallery.place, Place::Remote(_));
        let (state, work) = match file {
            Some(file) => {
                let work = PictureWork {
                    data: self.data.clone(),
                    program: self.program.clone(),
                    control: Arc::clone(&abort.control),
                    stop: Arc::clone(&abort.stop),
                    scale: window.scale_factor(),
                };
                let loading = cx.spawn(async move |this, cx| {
                    let loaded = work.load(file, cx).await;
                    // The view is gone when the window closes; then nobody waits for this.
                    this.update(cx, |this, cx| this.loaded(loaded, cx)).ok();
                });
                (State::Loading, loading)
            }
            // Only a server file cannot be named without a connection.
            None => (State::Refused(lost()), Task::ready(())),
        };
        let progress = if remote {
            Self::watch_progress(cx)
        } else {
            Task::ready(())
        };
        self.open = Some(Open {
            gallery,
            state,
            abort,
            _work: [work, progress],
        });
        cx.notify();
    }

    fn file(&self, gallery: &Gallery, entry: &Entry, cx: &App) -> Option<PictureFile> {
        let source = match gallery.place.child(&entry.name)? {
            Place::Local(path) => Origin::Local(path),
            Place::Remote(path) => {
                let Phase::Connected(files) = self.session.read(cx).phase() else {
                    return None;
                };
                Origin::Server(files.clone(), path)
            }
        };
        Some(PictureFile {
            source,
            name: entry.name.clone(),
            size: entry.size,
        })
    }

    fn watch_progress(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PROGRESS).await;
                let loading = this.update(cx, |this, cx| {
                    cx.notify();
                    this.is_loading()
                });
                if !loading.unwrap_or(false) {
                    break;
                }
            }
        })
    }

    fn is_loading(&self) -> bool {
        matches!(&self.open, Some(open) if matches!(open.state, State::Loading))
    }

    fn loaded(&mut self, loaded: Result<ShownPicture, Refusal>, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.state = match loaded {
            Ok(picture) => State::Ready(Box::new(Ready {
                picture,
                zoom: None,
                scroll: ScrollHandle::new(),
                drag: None,
                redraw: None,
            })),
            Err(refusal) => {
                tracing::warn!(?refusal, "a picture is not shown");
                State::Refused(refusal)
            }
        };
        cx.notify();
    }

    /// Fetches the same picture once more.
    pub(super) fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(gallery) = self.let_go(cx) {
            // The button that was pressed is gone.
            self.focus.focus(window, cx);
            self.load(gallery, window, cx);
        }
    }
}

/// What is said where the connection is gone.
fn lost() -> Refusal {
    Refusal::Unread(Unread::Server(RemoteError::Disconnected))
}

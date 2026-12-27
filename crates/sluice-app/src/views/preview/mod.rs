//! The preview of pictures, in a card over the file lists that pages through one of them.

mod bars;
mod loading;
mod screens;
mod stage;
mod zoom;

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Pixels, Point, Render, ScrollHandle, SharedString, Size,
    Styled as _, Task, Window, div,
};
use sluice_core::{Entry, FileKind, is_vector};
use sluice_remote::Control;

use crate::{
    components::{EditorFrame, file_icon},
    model::{Place, Refusal, Session, ShownPicture},
    services::Services,
};

/// What the preview asks of the file view.
pub(crate) enum PreviewEvent {
    /// Another picture is on screen, which the list selects, too.
    Shown(String),
    /// Download the server file on screen.
    Download(Entry),
    /// Open the vector graphics on screen as text.
    AsText(Entry),
}

/// The pictures of one list, and the one on screen.
pub(crate) struct Gallery {
    /// The folder they are in.
    pub(crate) place: Place,
    /// "Dieser PC" or the name of the server.
    pub(crate) title: SharedString,
    /// As the list showed them.
    pub(crate) pictures: Vec<Entry>,
    /// Which of them is on screen.
    pub(crate) at: usize,
}

impl Gallery {
    fn entry(&self) -> Option<&Entry> {
        self.pictures.get(self.at)
    }
}

/// Gives up what runs for a picture once it is not wanted any more.
#[derive(Default)]
struct Abort {
    control: Arc<Control>,
    stop: Arc<AtomicBool>,
}

impl Drop for Abort {
    fn drop(&mut self) {
        self.control.cancel();
        self.stop.store(true, Ordering::Relaxed);
    }
}

enum State {
    Loading,
    Refused(Refusal),
    Ready(Box<Ready>),
}

struct Ready {
    picture: ShownPicture,
    /// Percent of the picture's own size; `None` fits it into the room.
    zoom: Option<u16>,
    scroll: ScrollHandle,
    /// Where the pointer and the picture were when dragging started.
    drag: Option<(Point<Pixels>, Point<Pixels>)>,
    /// Draws vector graphics anew.
    redraw: Option<(Abort, Task<()>)>,
}

struct Open {
    gallery: Gallery,
    state: State,
    abort: Abort,
    /// Fetches and decodes, and shows how far a download is.
    _work: [Task<()>; 2],
}

/// The preview of one file view.
pub(crate) struct PreviewView {
    data: PathBuf,
    program: PathBuf,
    session: Entity<Session>,
    open: Option<Open>,
    /// The room of the picture, as it was last drawn.
    room: Size<Pixels>,
    focus: FocusHandle,
    /// Takes the keyboard with the next frame.
    opening: bool,
}

impl EventEmitter<PreviewEvent> for PreviewView {}

impl PreviewView {
    pub(crate) fn new(
        services: &Services,
        session: Entity<Session>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            data: services.store.folder().to_path_buf(),
            program: services.draw_program.clone(),
            session,
            open: None,
            room: Size::default(),
            focus: cx.focus_handle(),
            opening: false,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn show(&mut self, gallery: Gallery, window: &mut Window, cx: &mut Context<Self>) {
        self.opening = true;
        self.load(gallery, window, cx);
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.let_go(cx);
        cx.notify();
    }

    /// Ends what runs for the picture on screen and gives its pixels back to the graphics
    /// card.
    fn let_go(&mut self, cx: &mut Context<Self>) -> Option<Gallery> {
        let open = self.open.take()?;
        if let State::Ready(ready) = open.state {
            cx.drop_image(ready.picture.image, None);
        }
        Some(open.gallery)
    }

    /// The picture before or after the one on screen.
    fn page(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let at = open.gallery.at;
        let next = if forward {
            Some(at + 1).filter(|&next| next < open.gallery.pictures.len())
        } else {
            at.checked_sub(1)
        };
        // Only once there is somewhere to go: at either end the picture stays.
        let Some(next) = next else {
            return;
        };
        let Some(mut gallery) = self.let_go(cx) else {
            return;
        };
        gallery.at = next;
        if let Some(entry) = gallery.entry() {
            cx.emit(PreviewEvent::Shown(entry.name.clone()));
        }
        self.focus.focus(window, cx);
        self.load(gallery, window, cx);
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        let entry = self.open.as_ref().and_then(|open| open.gallery.entry());
        if let Some(entry) = entry.cloned() {
            cx.emit(PreviewEvent::Download(entry));
            self.close(cx);
        }
    }

    fn as_text(&mut self, cx: &mut Context<Self>) {
        let entry = self.open.as_ref().and_then(|open| open.gallery.entry());
        if let Some(entry) = entry.filter(|entry| is_vector(&entry.name)).cloned() {
            self.close(cx);
            cx.emit(PreviewEvent::AsText(entry));
        }
    }

    /// Escape is the frame's.
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "left" => self.page(false, window, cx),
            "right" => self.page(true, window, cx),
            "0" => self.zoom_to(None, window, cx),
            "1" => self.zoom_to(Some(100), window, cx),
            // Where "+" shares its key with "=", that is what arrives without Shift.
            "+" | "=" => self.zoom_step(true, window, cx),
            "-" => self.zoom_step(false, window, cx),
            "f4" => self.as_text(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Moves the keyboard into the view once it is there.
    fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.opening) {
            let focus = self.focus.clone();
            // After this frame, so that there is something to take it.
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
    }
}

impl Render for PreviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_keyboard(window, cx);
        let Some(open) = &self.open else {
            return div();
        };
        let Some(entry) = open.gallery.entry() else {
            return div();
        };
        let view = cx.entity();
        let close = move |_: &mut Window, cx: &mut App| view.update(cx, Self::close);
        let place = format!("{}, {}", open.gallery.title, open.gallery.place.text());
        let frame = EditorFrame::new(
            &self.focus,
            file_icon(FileKind::Image, cx),
            entry.name.clone(),
            place,
            Self::body(open, self.room, cx),
            close,
        )
        .tools(Self::tools(open, self.room, cx))
        .footer(Self::footer(open, cx));
        div()
            .absolute()
            .inset_0()
            .on_key_down(cx.listener(Self::key))
            .child(frame)
    }
}

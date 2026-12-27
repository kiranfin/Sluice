//! How the file view keeps up with its columns, its connection and the rest of the app.

use std::time::Duration;

use gpui_kit::{Context, Entity, Pixels, Point, Window};

use super::{
    Files, FilesEvent, column::ColumnView, command::Command, copy::Sending, dialogs::Question,
    moving::Move, side::Request, side::Side,
};
use crate::{
    components::{MenuLine, OpenMenu},
    model::{Catalog, Column, ColumnEvent, Edits, Place, Session, Transfers, Uploaded},
    strings,
};

/// From this many entries on, comparing again and again would be felt.
const LONG: usize = 2000;
/// How long after comparing such a list the next comparison waits.
const PAUSE: Duration = Duration::from_millis(100);

impl Files {
    /// Keeps the view up to date with what happens outside it. A tab in the back only follows
    /// its connection; the rest it catches up with when it comes forward.
    pub(super) fn watch(
        session: &Entity<Session>,
        catalog: &Entity<Catalog>,
        (transfers, edits): (&Entity<Transfers>, &Entity<Edits>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.observe(session, |this, _, cx| this.follow(cx)).detach();
        cx.observe_in(catalog, window, |this, _, window, cx| {
            this.keep_active_visible(window, cx);
            if this.front {
                this.compare_soon(cx);
            }
            cx.notify();
        })
        .detach();
        cx.observe(transfers, |this, _, cx| {
            if this.front {
                this.compare_soon(cx);
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(transfers, |this, _, arrived, cx| this.arrived(arrived, cx))
            .detach();
        cx.subscribe(edits, |this, _, saved: &Uploaded, cx| {
            this.saved(&saved.server, cx);
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            // Files may have changed while the user was elsewhere.
            if window.is_window_active() && this.front {
                this.refresh(cx);
            }
        })
        .detach();
    }

    /// Compares at once. With a long list, not again for a moment afterwards: a long queue
    /// reports many ends a second, and every comparison walks the list. What arrives
    /// meanwhile is taken in then.
    fn compare_soon(&mut self, cx: &mut Context<Self>) {
        if let Some(missed) = self.compare_pause.as_mut() {
            missed.1 = true;
            return;
        }
        self.compare(cx);
        if self.column(Side::Local, cx).read(cx).entries().len() < LONG {
            return;
        }
        let pause = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let after = |this: &mut Self, cx: &mut Context<Self>| {
                let Some((pause, missed)) = this.compare_pause.take() else {
                    return;
                };
                pause.detach();
                if missed {
                    this.compare_soon(cx);
                    cx.notify();
                }
            };
            // Nobody waits for it once the view is gone.
            this.update(cx, after).ok();
        });
        self.compare_pause = Some((pause, false));
    }

    pub(super) fn listen(view: &Entity<ColumnView>, window: &mut Window, cx: &mut Context<Self>) {
        let model = view.read(cx).model();
        cx.observe(&model, |this, _, cx| {
            // A click or an arrow key leaves both lists as they are, and comparing long
            // ones is not free.
            let listed =
                [Side::Local, Side::Remote].map(|side| this.column(side, cx).read(cx).revision());
            if listed != this.compared {
                this.compared = listed;
                this.compare(cx);
            }
            cx.notify();
        })
        .detach();
        let side = view.read(cx).side();
        cx.subscribe(&model, move |this, _, event, cx| {
            this.column_event(side, event, cx);
        })
        .detach();
        cx.subscribe_in(view, window, |this, _, request, window, cx| {
            this.requested(request, window, cx);
        })
        .detach();
    }

    fn column_event(&mut self, side: Side, event: &ColumnEvent, cx: &mut Context<Self>) {
        match event {
            ColumnEvent::Selected => {
                self.activate(side, cx);
                self.column(side.other(), cx).update(cx, Column::deselect);
            }
            ColumnEvent::Unopened { place, reason } => {
                self.tell_unopened(place, reason.clone(), cx);
            }
            ColumnEvent::NotShown(name) => {
                self.note = Some(strings::hidden_entry(name).into());
                cx.notify();
            }
        }
    }

    fn tell_unopened(
        &mut self,
        place: &Place,
        reason: Option<gpui_kit::SharedString>,
        cx: &mut Context<Self>,
    ) {
        let path = place.text();
        let (title, body) = match reason {
            None => (
                strings::NO_SUCH_FOLDER.into(),
                strings::folder_not_found(&path).into(),
            ),
            Some(reason) => (strings::FOLDER_NOT_OPENED.into(), reason),
        };
        // A question that is already open must not be replaced under the pointer.
        if self.question.is_none() {
            self.question = Some(Question::Notice {
                title,
                body,
                names: Vec::new(),
            });
        } else {
            self.note = Some(body);
        }
        cx.notify();
    }

    fn requested(&mut self, request: &Request, window: &mut Window, cx: &mut Context<Self>) {
        match request {
            Request::Copy {
                from,
                entries,
                into,
            } => self.copy(from, entries.clone(), into, cx),
            Request::Move {
                from,
                entries,
                into,
            } => {
                let wanted = Move {
                    from: from.clone(),
                    into: into.clone(),
                    entries: entries.clone(),
                };
                self.ask_move(wanted, cx);
            }
            Request::Hover(side, folder) => self.drag_over(*side, folder.clone(), cx),
            Request::Rename { folder, from, to } => {
                self.rename(folder.clone(), from.clone(), to, cx);
            }
            Request::CreateFolder { folder, name } => {
                self.create(folder.clone(), name.clone(), cx);
            }
            Request::Upload { paths, into } => {
                self.upload(paths.clone(), into.clone(), Sending::Picked, cx);
            }
            // A double click or Enter shows a picture, and edits everything else.
            Request::Edit if self.can(Command::Preview, cx) => {
                self.run(Command::Preview, window, cx);
            }
            Request::Edit => self.run(Command::Edit, window, cx),
            Request::Activate(side) => self.activate(*side, cx),
            Request::NewServer => cx.emit(FilesEvent::NewServer),
            Request::Manage(id) => cx.emit(FilesEvent::Manage(id.clone())),
            Request::Connect(id) => cx.emit(FilesEvent::Connect(id.clone())),
            Request::Menu(position) => {
                let lines = self.context_menu(cx);
                self.open_menu(lines, *position, window, cx);
            }
            Request::Star(side, position) => {
                let lines = self.star_menu(*side, cx);
                self.open_menu(lines, *position, window, cx);
            }
        }
    }

    fn open_menu(
        &mut self,
        lines: Vec<MenuLine>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some(OpenMenu::new(lines, Some(position), close, window, cx));
        cx.notify();
    }
}

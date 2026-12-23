//! This PC on the left, the server on the right, and everything that can be done with them.

mod change;
mod column;
mod command;
mod connection;
mod copy;
mod dialogs;
mod pair;
mod path;
mod rows;
mod side;
mod states;
mod status;
mod welcome;

use std::{sync::Arc, time::Duration};

use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString, Styled as _, Window, div,
    px,
};
use sluice_core::ServerProfile;
use sluice_remote::{Job, RemoteFs};

use crate::{
    components::{FieldEvent, FieldState, OpenMenu, field_state},
    model::{Arrived, Catalog, Column, ColumnEvent, Phase, Place, Session, Transfers},
    services::Services,
};
use column::ColumnView;
pub(crate) use command::Command;
use dialogs::Question;
use side::{Request, Side};

/// Arrivals are collected this long before the folders are read again.
const REFRESH_DELAY: Duration = Duration::from_millis(300);

/// What the file view asks of its owner.
pub(crate) enum FilesEvent {
    /// Open the form for a new server.
    NewServer,
}

/// The file view. It points both columns at the folders of the connected server.
pub(crate) struct Files {
    services: Services,
    catalog: Entity<Catalog>,
    session: Entity<Session>,
    transfers: Entity<Transfers>,
    local: Entity<ColumnView>,
    remote: Entity<ColumnView>,
    /// The column that menus and keys apply to.
    active: Side,
    /// The open menu of the right mouse button.
    menu: Option<OpenMenu>,
    /// The connection the columns currently show.
    shown: Option<u64>,
    /// What runs right now and has to finish before the next change.
    busy: Option<&'static str>,
    /// Something to tell the user, until they close it.
    note: Option<SharedString>,
    question: Option<Question>,
    /// The name field of the rename and new folder dialogs.
    name: Entity<FieldState>,
    dialog_focus: FocusHandle,
    /// Where the keyboard goes back to once the dialog on screen closes.
    dialog_return: Option<FocusHandle>,
    /// Columns that are read again soon: this PC and the server.
    stale: [bool; 2],
}

impl EventEmitter<FilesEvent> for Files {}

impl Files {
    pub(crate) fn new(
        services: Services,
        catalog: Entity<Catalog>,
        session: Entity<Session>,
        transfers: Entity<Transfers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut column = |side| {
            let model = cx.new(|cx| Column::new(catalog.clone(), cx));
            cx.new(|cx| ColumnView::new(side, model, session.clone(), catalog.clone(), cx))
        };
        let (local, remote) = (column(Side::Local), column(Side::Remote));
        let name = field_state("", false, window, cx);
        cx.observe(&session, |this, _, cx| this.follow(cx)).detach();
        cx.observe(&catalog, |this, _, cx| this.compare(cx))
            .detach();
        cx.observe(&transfers, |this, _, cx| {
            this.compare(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&transfers, |this, _, arrived, cx| this.arrived(arrived, cx))
            .detach();
        cx.subscribe(&name, |this, _, event, cx| {
            if matches!(event, FieldEvent::PressEnter { .. }) {
                this.confirm(cx);
            }
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            // Files may have changed while the user was elsewhere.
            if window.is_window_active() {
                this.refresh(cx);
            }
        })
        .detach();
        for view in [&local, &remote] {
            Self::listen(view, window, cx);
        }
        let mut this = Self {
            services,
            catalog,
            session,
            transfers,
            local,
            remote,
            active: Side::Local,
            menu: None,
            shown: None,
            busy: None,
            note: None,
            question: None,
            name,
            dialog_focus: cx.focus_handle(),
            dialog_return: None,
            stale: [false; 2],
        };
        // This PC is on screen before any server is.
        this.follow(cx);
        this
    }

    fn listen(view: &Entity<ColumnView>, window: &mut Window, cx: &mut Context<Self>) {
        let model = view.read(cx).model();
        cx.observe(&model, |this, _, cx| {
            this.compare(cx);
            cx.notify();
        })
        .detach();
        let side = view.read(cx).side();
        cx.subscribe(&model, move |this, _, event, cx| match event {
            ColumnEvent::Selected => {
                this.activate(side, cx);
                this.column(side.other(), cx).update(cx, Column::deselect);
            }
            ColumnEvent::Navigated { from } => this.follow_navigation(side, from.as_ref(), cx),
        })
        .detach();
        cx.subscribe_in(view, window, |this, _, request, window, cx| match request {
            Request::Copy {
                from,
                entries,
                into,
            } => this.copy(from, entries.clone(), into, cx),
            Request::Upload { paths, into } => this.upload(paths.clone(), into.clone(), cx),
            Request::Activate(side) => this.activate(*side, cx),
            Request::NewServer => cx.emit(FilesEvent::NewServer),
            Request::Menu(position) => {
                let lines = this.context_menu(cx);
                let close = |this: &mut Self, cx: &mut Context<Self>| {
                    this.menu = None;
                    cx.notify();
                };
                this.menu = Some(OpenMenu::new(lines, Some(*position), close, window, cx));
                cx.notify();
            }
        })
        .detach();
    }

    fn activate(&mut self, side: Side, cx: &mut Context<Self>) {
        if self.active != side {
            self.active = side;
            for view in [&self.local, &self.remote] {
                view.update(cx, |view, cx| view.set_active(view.side() == side, cx));
            }
            cx.notify();
        }
    }

    fn view(&self, side: Side) -> &Entity<ColumnView> {
        match side {
            Side::Local => &self.local,
            Side::Remote => &self.remote,
        }
    }

    fn column(&self, side: Side, cx: &gpui_kit::App) -> Entity<Column> {
        self.view(side).read(cx).model()
    }

    fn place(&self, side: Side, cx: &gpui_kit::App) -> Option<Place> {
        self.column(side, cx).read(cx).place().cloned()
    }

    /// The server the columns show, while it is connected.
    fn connection(&self, cx: &gpui_kit::App) -> Option<(ServerProfile, Arc<dyn RemoteFs>)> {
        let session = self.session.read(cx);
        let Phase::Connected(files) = session.phase() else {
            return None;
        };
        Some((session.server(cx)?.clone(), files.clone()))
    }

    /// Reads both folders again.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        for side in [Side::Local, Side::Remote] {
            self.column(side, cx).update(cx, Column::refresh);
        }
    }

    fn arrived(&mut self, arrived: &Arrived, cx: &mut Context<Self>) {
        let ours = self
            .connection(cx)
            .is_some_and(|(server, _)| server.id == arrived.server);
        if ours {
            let side = match arrived.job {
                Job::Upload { .. } => Side::Remote,
                Job::Download { .. } => Side::Local,
            };
            self.refresh_soon(side, cx);
        }
    }

    /// Reads a folder again shortly, once for many arrivals.
    fn refresh_soon(&mut self, side: Side, cx: &mut Context<Self>) {
        let waiting = self.stale.contains(&true);
        self.stale[usize::from(side == Side::Remote)] = true;
        if waiting {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REFRESH_DELAY).await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                let stale = std::mem::take(&mut this.stale);
                for (side, stale) in [Side::Local, Side::Remote].into_iter().zip(stale) {
                    if stale {
                        this.column(side, cx).update(cx, Column::refresh);
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let command = match event.keystroke.key.as_str() {
            "delete" => Command::Delete,
            "f2" => Command::Rename,
            "f5" => Command::Refresh,
            "escape" => Command::Deselect,
            "a" if event.keystroke.modifiers.control => Command::SelectAll,
            _ => return,
        };
        self.run(command, cx);
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let half = |view: &Entity<ColumnView>| div().flex_1().min_w_0().child(view.clone());
        let columns = div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .child(half(&self.local))
            .child(half(&self.remote));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .on_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
            .children(self.note(cx))
            .child(columns)
            .children(self.menu.as_ref().map(OpenMenu::element))
    }
}

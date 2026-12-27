//! This PC on the left, the server on the right, and everything that can be done with them.

mod archive;
mod change;
mod clipboard;
mod column;
mod command;
mod comparison;
mod connection;
mod copy;
mod dialogs;
mod differences;
mod editing;
mod editor;
mod filter;
mod follow;
mod front;
mod heading;
mod here;
mod list_keys;
mod pair;
mod path;
mod permissions;
mod pointer;
mod preview;
mod rights;
mod rows;
mod searching;
mod side;
mod star;
mod states;
mod status;
mod toast;
mod watch;
mod welcome;

use std::{path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};
use sluice_core::{Layout, Panes, RemotePath, ServerId, ServerProfile};
use sluice_remote::RemoteFs;

use crate::views::{preview::PreviewView, versions::Subject};
use crate::{
    components::{Limits, OpenMenu, Split},
    model::{Archives, Catalog, Column, Edits, Phase, Place, Session, Transfers, Versions},
    services::Services,
};
use archive::ArchiveAsk;
use column::ColumnView;
pub(crate) use command::Command;
use comparison::Comparing;
use dialogs::Question;
use front::Cover;
use searching::ServerSearch;
pub(crate) use side::Side;
pub(crate) use star::mark_text;

/// How narrow a column can be dragged.
const COLUMN_MIN: f32 = 260.;

/// What the file view asks of its owner.
pub(crate) enum FilesEvent {
    /// Open the form for a new server.
    NewServer,
    /// Open this server, here or in the tab that has it.
    Connect(ServerId),
    /// Show what differs between two versions of a file.
    Differences {
        versions: Box<Versions>,
        /// Whether closing leads back to the comparison of the folders.
        from_comparison: bool,
    },
    /// Show the earlier versions of a server file.
    Versions(Box<Subject>),
    /// Open the terminal in this folder of the server.
    TerminalHere(RemotePath),
    /// Show what is added to this server file.
    FollowLog(RemotePath),
    /// Open the form of this server.
    Manage(ServerId),
    /// Open the form of this server where its pairs and bookmarks are.
    ManageFolders(ServerId),
}

/// The file view of one tab. It points both columns at the folders of its server.
pub(crate) struct Files {
    services: Services,
    catalog: Entity<Catalog>,
    session: Entity<Session>,
    transfers: Entity<Transfers>,
    edits: Entity<Edits>,
    archives: Entity<Archives>,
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
    /// A short word about what just happened.
    said: Option<toast::Said>,
    question: Option<Question>,
    /// The dialog for rights, below any question.
    permissions: Option<rights::Permissions>,
    /// The dialog for unpacking or packing, below any question.
    archive: Option<ArchiveAsk>,
    /// Whether the dialog on screen lost the keyboard to the one before it.
    refocus: bool,
    comparing: Option<Comparing>,
    /// What lay over the columns last, until they have the keyboard back.
    covered: Option<Cover>,
    /// The search on the server, kept while it is closed.
    search: Option<ServerSearch>,
    /// The preview of pictures, once one was asked for.
    preview: Option<Entity<PreviewView>>,
    dialog_focus: FocusHandle,
    /// Where the keyboard goes back to once the dialog on screen closes.
    dialog_return: Option<FocusHandle>,
    /// Columns that are read again soon: this PC and the server.
    stale: [bool; 2],
    /// Whether the tab is the one on screen.
    front: bool,
    /// Changes on the server that have not ended yet.
    changing: usize,
    /// Folders to open instead of the saved ones, once.
    resume: Option<(PathBuf, RemotePath)>,
    /// The uploads the question for writing directly names.
    asked_direct: Vec<u64>,
}

impl EventEmitter<FilesEvent> for Files {}

impl Files {
    pub(crate) fn new(
        services: Services,
        catalog: Entity<Catalog>,
        session: Entity<Session>,
        (transfers, edits, archives): (Entity<Transfers>, Entity<Edits>, Entity<Archives>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut column = |side| {
            let model = cx.new(|cx| Column::new(catalog.clone(), cx));
            let shared = (catalog.clone(), edits.clone());
            cx.new(|cx| ColumnView::new(side, model, session.clone(), shared, window, cx))
        };
        let (local, remote) = (column(Side::Local), column(Side::Remote));
        Self::watch(&session, &catalog, (&transfers, &edits), window, cx);
        for view in [&local, &remote] {
            Self::listen(view, window, cx);
        }
        let mut this = Self {
            services,
            catalog,
            session,
            transfers,
            edits,
            archives,
            local,
            remote,
            active: Side::Local,
            menu: None,
            shown: None,
            busy: None,
            note: None,
            said: None,
            question: None,
            permissions: None,
            archive: None,
            refocus: false,
            comparing: None,
            covered: None,
            search: None,
            preview: None,
            dialog_focus: cx.focus_handle(),
            dialog_return: None,
            stale: [false; 2],
            front: true,
            changing: 0,
            resume: None,
            asked_direct: Vec::new(),
        };
        this.keep_active_visible(window, cx);
        // This PC is on screen before any server is.
        this.follow(cx);
        this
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

    /// Whether the keyboard is in a path or name field of a column.
    pub(crate) fn is_typing(&self, window: &Window, cx: &gpui_kit::App) -> bool {
        [&self.local, &self.remote]
            .iter()
            .any(|view| view.read(cx).is_typing(window, cx))
    }

    /// The columns the layout shows, this PC first.
    fn visible_sides(&self, cx: &gpui_kit::App) -> &'static [Side] {
        match self.catalog.read(cx).settings().layout.panes {
            Panes::Both => &[Side::Local, Side::Remote],
            Panes::ServerOnly => &[Side::Remote],
        }
    }

    /// Menus and keys never apply to a column that is not on screen.
    fn keep_active_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.visible_sides(cx).contains(&self.active) {
            return;
        }
        let had_keyboard = self
            .view(self.active)
            .read(cx)
            .focus_handle()
            .is_focused(window);
        // What is selected out of sight must not be acted on later.
        self.column(self.active, cx).update(cx, Column::deselect);
        self.activate(Side::Remote, cx);
        if had_keyboard {
            self.take_keyboard(window, cx);
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A field being typed in keeps its keys.
        if self.is_typing(window, cx) {
            return;
        }
        // What works everywhere is caught by the window before it gets here.
        let command = Command::ALL
            .into_iter()
            .find(|command| !command.works_everywhere(cx) && command.takes(&event.keystroke, cx));
        // Escape closes an open filter first, the next one deselects.
        if command == Some(Command::Deselect) && self.close_filter(window, cx) {
            return;
        }
        if let Some(command) = command {
            self.run(command, window, cx);
        }
    }

    fn close_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.view(self.active)
            .update(cx, |view, cx| view.close_filter(window, cx))
    }

    fn columns(&self, cx: &mut Context<Self>) -> AnyElement {
        let layout = &self.catalog.read(cx).settings().layout;
        let share = Layout::share(layout.split_share.unwrap_or(Layout::WHOLE / 2));
        if layout.panes == Panes::ServerOnly {
            return div()
                .flex_1()
                .min_h_0()
                .child(self.remote.clone())
                .into_any_element();
        }
        let limits = Limits {
            sized: (COLUMN_MIN, f32::MAX),
            rest: COLUMN_MIN,
        };
        let catalog = self.catalog.clone();
        let split = Split::columns(
            "split-columns",
            share,
            limits,
            self.local.clone(),
            self.remote.clone(),
        )
        .on_resize(move |share, _, cx| {
            let share = Some(Layout::thousandths(share));
            catalog.update(cx, |catalog, cx| {
                catalog.drag_settings(move |settings| settings.layout.split_share = share, cx);
            });
        });
        div().flex_1().min_h_0().child(split).into_any_element()
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .gap(px(8.))
            .on_key_down(cx.listener(Self::key))
            .children(self.note(cx))
            .child(self.columns(cx))
            .children(self.toast(cx))
            .children(self.menu.as_ref().map(OpenMenu::element))
    }
}

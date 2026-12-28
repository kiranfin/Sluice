//! The search on the server, over the page like the comparison: what is asked, the hits as
//! they arrive and what becomes of the one that is picked. It stays with its folder while
//! it is closed, so that the result is there again.

mod bar;
mod body;
mod footer;
mod keys;
mod run;

use gpui_kit::{
    Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Task,
    UniformListScrollHandle, Window, div,
};
use sluice_core::{
    IgnoreRules, LookIn, Protocol, RemotePath, SearchHit, SearchQuestion, ServerId, ServerProfile,
};

use crate::{
    components::{EditorFrame, FieldEvent, FieldState, field_state, icon},
    model::{Findings, FoundRow, Session},
    strings, theme,
};

/// The folder of a server that is searched.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SearchPlace {
    pub(crate) server: ServerId,
    pub(crate) folder: RemotePath,
}

/// What the view cannot do by itself.
pub(crate) enum ServerSearchEvent {
    Close,
    /// Show this file or folder in the list of the server.
    Reveal(RemotePath),
    /// Open this file at this line.
    OpenLine(RemotePath, u64),
}

enum Stage {
    /// Nothing has been asked yet.
    Before,
    /// The server is looking.
    Running,
    /// Everything has been looked through.
    Done,
    /// The user ended it.
    Stopped,
    /// It has as many hits as it takes.
    Full,
    Lost,
    Failed(SharedString),
}

/// What can be switched on for a search.
#[derive(Clone, Copy, Default)]
struct Switches {
    case_matters: bool,
    with_ignored: bool,
}

/// The search of one folder.
pub(crate) struct ServerSearchView {
    session: Entity<Session>,
    place: SearchPlace,
    name: SharedString,
    protocol: Protocol,
    /// The ignored names of the server.
    ignored: IgnoreRules,
    field: Entity<FieldState>,
    look_in: LookIn,
    switches: Switches,
    /// Whether the server turned out to run no commands.
    no_commands: bool,
    stage: Stage,
    /// What the hits on screen were asked for.
    asked: Option<SearchQuestion>,
    found: Findings,
    /// Folders the account may not read.
    refused: usize,
    /// The row the keys apply to.
    current: Option<usize>,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    list_focus: FocusHandle,
    /// Whether it is on screen.
    shown: bool,
    /// Reads the running search; dropping it stops the search on the server.
    work: Option<Task<()>>,
    _field_events: Subscription,
}

impl EventEmitter<ServerSearchEvent> for ServerSearchView {}

impl ServerSearchView {
    pub(crate) fn new(
        session: Entity<Session>,
        server: &ServerProfile,
        folder: RemotePath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // Its hint depends on what is searched, so it is set here and not by the field.
        let field = field_state("", false, window, cx);
        cx.observe_global_in::<strings::Spoken>(window, |this, window, cx| {
            this.set_look_in(this.look_in, window, cx);
        })
        .detach();
        let entered = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            if matches!(event, FieldEvent::PressEnter { .. }) {
                this.start(window, cx);
            }
        });
        // A row or button that had the keyboard can go away with the next search.
        cx.on_focus_lost(window, Self::take_keyboard_back).detach();
        let mut this = Self {
            session,
            place: SearchPlace {
                server: server.id.clone(),
                folder,
            },
            name: server.name.clone().into(),
            protocol: server.protocol,
            ignored: server.ignore.clone(),
            field,
            look_in: LookIn::Names,
            switches: Switches::default(),
            no_commands: false,
            stage: Stage::Before,
            asked: None,
            found: Findings::default(),
            refused: 0,
            current: None,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            list_focus: cx.focus_handle(),
            shown: false,
            work: None,
            _field_events: entered,
        };
        this.set_look_in(LookIn::Names, window, cx);
        this
    }

    /// Whether it searches this folder of this server.
    pub(crate) fn is_for(&self, place: &SearchPlace) -> bool {
        self.place == *place
    }

    pub(crate) fn is_shown(&self) -> bool {
        self.shown
    }

    /// Comes on screen and takes the keyboard.
    pub(crate) fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = true;
        let focus = self.keyboard_home(cx);
        // After this frame, so that there is something to take it.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.shown = false;
        cx.emit(ServerSearchEvent::Close);
        cx.notify();
    }

    /// Only names can be looked at, over FTP and where no commands run.
    fn names_only(&self) -> bool {
        self.protocol != Protocol::Sftp || self.no_commands
    }

    /// Switches between names and contents, which asks anew.
    fn look(&mut self, look_in: LookIn, window: &mut Window, cx: &mut Context<Self>) {
        // Either way the text comes next, and Enter is to search for it.
        self.field.update(cx, |field, cx| field.focus(window, cx));
        if look_in == self.look_in {
            return;
        }
        self.forget();
        self.set_look_in(look_in, window, cx);
        cx.notify();
    }

    fn set_look_in(&mut self, look_in: LookIn, window: &mut Window, cx: &mut Context<Self>) {
        self.look_in = look_in;
        let hint = match look_in {
            LookIn::Names => strings::SEARCH_NAMES_HINT,
            LookIn::Contents => strings::SEARCH_CONTENTS_HINT,
        };
        self.field
            .update(cx, |field, cx| field.set_placeholder(hint, window, cx));
    }

    /// Does what the hit in `row` stands for.
    fn pick(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(FoundRow::Hit(at)) = self.found.rows().get(row) else {
            return;
        };
        let Some(hit) = self.found.hit(*at) else {
            return;
        };
        let event = match hit {
            SearchHit::Name { path, .. } => ServerSearchEvent::Reveal(path.clone()),
            SearchHit::Line { path, number, .. } => {
                ServerSearchEvent::OpenLine(path.clone(), *number)
            }
        };
        self.current = Some(row);
        if matches!(event, ServerSearchEvent::Reveal(_)) {
            self.shown = false;
        }
        cx.emit(event);
        cx.notify();
    }

    fn title_place(&self) -> SharedString {
        format!("{}, {}", self.name, self.place.folder.as_str()).into()
    }
}

impl Render for ServerSearchView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let bar = self.bar(cx);
        let body = self.body(cx);
        let footer = self.footer(cx);
        let frame = EditorFrame::new(
            &self.focus,
            icon("find", muted),
            strings::SEARCH_SERVER,
            self.title_place(),
            body,
            move |_, cx| view.update(cx, Self::close),
        )
        .bar(bar)
        .footer(footer);
        div()
            .absolute()
            .inset_0()
            .on_key_down(cx.listener(Self::key))
            .child(frame)
    }
}

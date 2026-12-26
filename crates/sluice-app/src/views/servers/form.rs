//! What the form on the right holds: a new connection, or changes to a saved one.

mod loading;

use std::path::PathBuf;

use gpui_kit::{Context, Entity, Subscription, Window};
use sluice_core::{AgentKey, Bookmark, CommandId, Protocol, ServerIcon, ServerId, ServerProfile};

use super::{
    Servers,
    after::after_choice,
    agent::AgentKeys,
    commands::CommandFields,
    draft::{Draft, LoginChoice},
    folders::PairFields,
    jump::jump_choice,
};
use crate::{
    components::{Choice, FieldEvent, FieldState, field_state},
    strings,
};

/// The boxes of the form that are ticked for a server.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ticks {
    /// It is a live server.
    pub(super) production: bool,
    /// Earlier versions of replaced files are kept.
    pub(super) versions: bool,
}

/// What a new server starts with.
impl Default for Ticks {
    fn default() -> Self {
        Self {
            production: false,
            versions: true,
        }
    }
}

/// Fields and choices of the form.
pub(super) struct Form {
    pub(super) name: Entity<FieldState>,
    pub(super) group: Entity<FieldState>,
    pub(super) host: Entity<FieldState>,
    pub(super) port: Entity<FieldState>,
    pub(super) user: Entity<FieldState>,
    pub(super) password: Entity<FieldState>,
    pub(super) remote_dir: Entity<FieldState>,
    pub(super) web_address: Entity<FieldState>,
    /// The further pairs of the saved server.
    pub(super) pairs: Vec<PairFields>,
    /// Its bookmarks.
    pub(super) marks: Vec<Bookmark>,
    /// Its server commands.
    pub(super) commands: Vec<CommandFields>,
    /// The one of them that follows an upload, and the choice of it.
    pub(super) after: Option<CommandId>,
    pub(super) afters: Choice<Option<CommandId>>,
    pub(super) ignore: Entity<FieldState>,
    pub(super) icon: ServerIcon,
    /// Whether all icons are folded out.
    pub(super) all_icons: bool,
    pub(super) color: Option<u8>,
    pub(super) protocol: Protocol,
    pub(super) protocols: Choice<Protocol>,
    pub(super) login: LoginChoice,
    pub(super) ask: bool,
    pub(super) key: Option<PathBuf>,
    pub(super) agent_key: Option<AgentKey>,
    /// What the SSH agents hold, and the choice of one of it.
    pub(super) agent: AgentKeys,
    pub(super) jump: Option<ServerId>,
    /// The choice of the jump host among the saved servers.
    pub(super) jumps: Choice<Option<ServerId>>,
    pub(super) local_dir: Option<PathBuf>,
    pub(super) ticks: Ticks,
    /// The saved server being changed.
    pub(super) editing: Option<ServerId>,
    /// That server as the form was filled with it.
    pub(super) shown: Option<ServerProfile>,
    /// The server a new one was duplicated from, whose password it may take over.
    pub(super) copy_of: Option<ServerProfile>,
    pub(super) error: Option<&'static str>,
    /// The form as it was filled, to tell whether something would be lost.
    base: Draft,
    _typing: Vec<Subscription>,
}

impl Form {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Servers>) -> Self {
        let mut typing = Vec::new();
        let mut field = |hint, masked| {
            let state = field_state(hint, masked, window, cx);
            typing.push(listen(&state, window, cx));
            state
        };
        let name = field(strings::NAME_HINT, false);
        let group = field(strings::NO_GROUP, false);
        let host = field(strings::HOST_HINT, false);
        let port = field("22", false);
        let user = field("", false);
        let password = field("", true);
        let remote_dir = field(strings::REMOTE_DIR_HINT, false);
        let web_address = field(strings::WEB_HINT, false);
        let ignore = field("", false);
        ignore.update(cx, |state, cx| {
            state.set_value(Draft::default().ignore, window, cx);
        });
        Self {
            name,
            group,
            host,
            port,
            user,
            password,
            remote_dir,
            web_address,
            pairs: Vec::new(),
            marks: Vec::new(),
            commands: Vec::new(),
            after: None,
            afters: after_choice(
                &[(None, strings::NOTHING_AFTER.to_owned())],
                None,
                window,
                cx,
            ),
            ignore,
            icon: ServerIcon::default(),
            all_icons: false,
            color: None,
            protocol: Protocol::default(),
            protocols: protocol_choice(Protocol::default(), window, cx),
            login: LoginChoice::default(),
            ask: false,
            key: None,
            agent_key: None,
            agent: AgentKeys::new(window, cx),
            jump: None,
            jumps: jump_choice(&[(None, strings::DIRECT.to_owned())], None, window, cx),
            local_dir: None,
            ticks: Ticks::default(),
            editing: None,
            shown: None,
            copy_of: None,
            error: None,
            base: Draft::default(),
            _typing: typing,
        }
    }

    /// Whether the form holds something that is not saved.
    pub(super) fn dirty(&self, cx: &gpui_kit::App) -> bool {
        // A duplicate is only in the form until it is saved.
        let unsaved = self.copy_of.is_some() || !self.password(cx).is_empty();
        self.draft(cx) != self.base || unsaved
    }

    /// What is typed at the moment.
    pub(super) fn draft(&self, cx: &gpui_kit::App) -> Draft {
        let text = |state: &Entity<FieldState>| state.read(cx).value().to_string();
        Draft {
            name: text(&self.name),
            group: text(&self.group),
            production: self.ticks.production,
            icon: self.icon,
            color: self.color,
            protocol: self.protocol,
            host: text(&self.host),
            port: text(&self.port),
            user: text(&self.user),
            login: self.login,
            ask: self.ask,
            key: self.key.clone(),
            agent_key: self.agent_key.clone(),
            jump: self.jump.clone(),
            local_dir: self.local_dir.clone(),
            remote_dir: text(&self.remote_dir),
            web_address: text(&self.web_address),
            more_pairs: self.pairs.iter().map(|pair| pair.pair(cx)).collect(),
            bookmarks: self.marks.clone(),
            commands: self.commands.iter().map(|one| one.command(cx)).collect(),
            after_upload: self.after.clone(),
            ignore: text(&self.ignore),
            versions: self.ticks.versions,
        }
    }

    pub(super) fn password(&self, cx: &gpui_kit::App) -> String {
        self.password.read(cx).value().to_string()
    }

    /// Takes another protocol over from the choice.
    pub(super) fn pick_protocol(
        &mut self,
        protocol: Protocol,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        let mut draft = self.draft(cx);
        if let Some(port) = draft.switch(protocol) {
            self.port
                .update(cx, |state, cx| state.set_value(port, window, cx));
        }
        self.login = draft.login;
        self.jump = draft.jump;
        self.hint_port(protocol, window, cx);
    }

    /// An empty port field means the usual one of the protocol.
    fn hint_port(&mut self, protocol: Protocol, window: &mut Window, cx: &mut Context<Servers>) {
        self.protocol = protocol;
        let hint = protocol.default_port().to_string();
        self.port
            .update(cx, |state, cx| state.set_placeholder(hint, window, cx));
    }
}

/// Keeps the dialog in step with what is typed into a field of the form.
pub(super) fn listen(
    state: &Entity<FieldState>,
    window: &mut Window,
    cx: &mut Context<Servers>,
) -> Subscription {
    cx.subscribe_in(state, window, |this, _, event, window, cx| match event {
        FieldEvent::PressEnter { .. } => this.connect(window, cx),
        // Whether "save" is offered depends on what is typed.
        FieldEvent::Change => cx.notify(),
        _ => {}
    })
}

/// The select of the protocol, showing `chosen`.
fn protocol_choice(
    chosen: Protocol,
    window: &mut Window,
    cx: &mut Context<Servers>,
) -> Choice<Protocol> {
    let pick = |this: &mut Servers, protocol, window: &mut Window, cx: &mut Context<Servers>| {
        this.form.pick_protocol(protocol, window, cx);
        this.refresh_jump_choice(window, cx);
        cx.notify();
    };
    Choice::new(&strings::PROTOCOLS, &chosen, pick, window, cx)
}

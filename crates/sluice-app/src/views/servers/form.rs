//! What the form on the right holds: a new connection, or changes to a saved one.

use std::path::PathBuf;

use gpui_kit::{Context, Entity, Subscription, Window};
use sluice_core::{AgentKey, Bookmark, Protocol, ServerIcon, ServerId, ServerProfile};

use super::{
    Servers,
    agent::AgentKeys,
    draft::{Draft, LoginChoice},
    folders::PairFields,
    jump::jump_choice,
};
use crate::{
    components::{Choice, FieldEvent, FieldState, field_state},
    strings,
};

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
    /// Whether earlier versions of replaced files are kept.
    pub(super) versions: bool,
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
        let mut field = |hint, masked| field_state(hint, masked, window, cx);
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
        let fields = [
            &name,
            &group,
            &host,
            &port,
            &user,
            &password,
            &remote_dir,
            &web_address,
            &ignore,
        ];
        let typing = fields.map(|state| listen(state, window, cx)).into();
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
            versions: true,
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
            ignore: text(&self.ignore),
            versions: self.versions,
        }
    }

    pub(super) fn password(&self, cx: &gpui_kit::App) -> String {
        self.password.read(cx).value().to_string()
    }

    fn fill(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Servers>) {
        self.base = draft.clone();
        let values = [
            (&self.name, draft.name),
            (&self.group, draft.group),
            (&self.host, draft.host),
            (&self.port, draft.port),
            (&self.user, draft.user),
            (&self.password, String::new()),
            (&self.remote_dir, draft.remote_dir),
            (&self.web_address, draft.web_address),
            (&self.ignore, draft.ignore),
        ];
        for (state, value) in values {
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.icon = draft.icon;
        self.all_icons = false;
        self.color = draft.color;
        self.login = draft.login;
        self.ask = draft.ask;
        self.key = draft.key;
        self.agent_key = draft.agent_key;
        self.jump = draft.jump;
        self.local_dir = draft.local_dir;
        let pairs = draft.more_pairs.iter();
        self.pairs = pairs
            .map(|pair| PairFields::new(pair, window, cx))
            .collect();
        self.marks = draft.bookmarks;
        self.versions = draft.versions;
        self.copy_of = None;
        self.error = None;
        self.protocols = protocol_choice(draft.protocol, window, cx);
        self.hint_port(draft.protocol, window, cx);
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

    pub(super) fn load(
        &mut self,
        server: &ServerProfile,
        saved_password: bool,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        self.fill(Draft::of(server), window, cx);
        self.editing = Some(server.id.clone());
        self.shown = Some(server.clone());
        self.hint_password(saved_password, window, cx);
    }

    /// A new server that starts as `original` under another name.
    pub(super) fn load_copy(
        &mut self,
        original: ServerProfile,
        saved_password: bool,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        let draft = Draft {
            name: strings::copy_name(&original.name),
            ..Draft::of(&original)
        };
        self.fill(draft, window, cx);
        self.editing = None;
        self.shown = None;
        self.copy_of = Some(original);
        self.hint_password(saved_password, window, cx);
    }

    /// Back to an empty form for a new connection.
    pub(super) fn reset(&mut self, window: &mut Window, cx: &mut Context<Servers>) {
        self.fill(Draft::default(), window, cx);
        self.editing = None;
        self.shown = None;
        self.hint_password(false, window, cx);
    }

    /// An empty password field means "leave the saved one alone".
    fn hint_password(&self, saved: bool, window: &mut Window, cx: &mut Context<Servers>) {
        let hint = if saved { strings::PASSWORD_KEPT } else { "" };
        self.password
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

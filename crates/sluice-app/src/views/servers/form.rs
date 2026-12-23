//! What the form on the right holds: a new connection, or changes to a saved one.

use std::path::PathBuf;

use gpui_kit::{Context, Entity, Subscription, Window};
use sluice_core::{ServerId, ServerProfile};

use super::{
    Servers,
    draft::{Draft, LoginChoice},
};
use crate::{
    components::{FieldEvent, FieldState, field_state},
    strings,
};

/// Fields and choices of the form.
pub(super) struct Form {
    pub(super) name: Entity<FieldState>,
    pub(super) host: Entity<FieldState>,
    pub(super) port: Entity<FieldState>,
    pub(super) user: Entity<FieldState>,
    pub(super) password: Entity<FieldState>,
    pub(super) remote_dir: Entity<FieldState>,
    pub(super) ignore: Entity<FieldState>,
    pub(super) login: LoginChoice,
    pub(super) ask: bool,
    pub(super) key: Option<PathBuf>,
    pub(super) local_dir: Option<PathBuf>,
    /// The saved server being changed.
    pub(super) editing: Option<ServerId>,
    pub(super) error: Option<&'static str>,
    /// The form as it was filled, to tell whether something would be lost.
    base: Draft,
    _typing: Vec<Subscription>,
}

impl Form {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Servers>) -> Self {
        let mut field = |hint, masked| field_state(hint, masked, window, cx);
        let name = field(strings::NAME_HINT, false);
        let host = field(strings::HOST_HINT, false);
        let port = field("22", false);
        let user = field("", false);
        let password = field("", true);
        let remote_dir = field(strings::REMOTE_DIR_HINT, false);
        let ignore = field("", false);
        ignore.update(cx, |state, cx| {
            state.set_value(Draft::default().ignore, window, cx);
        });
        let typing = [&name, &host, &port, &user, &password, &remote_dir, &ignore]
            .map(|state| {
                cx.subscribe_in(state, window, |this, _, event, window, cx| match event {
                    FieldEvent::PressEnter { .. } => this.connect(window, cx),
                    // Whether "save" is offered depends on what is typed.
                    FieldEvent::Change => cx.notify(),
                    _ => {}
                })
            })
            .into();
        Self {
            name,
            host,
            port,
            user,
            password,
            remote_dir,
            ignore,
            login: LoginChoice::default(),
            ask: false,
            key: None,
            local_dir: None,
            editing: None,
            error: None,
            base: Draft::default(),
            _typing: typing,
        }
    }

    /// Whether the form holds something that is not saved.
    pub(super) fn dirty(&self, cx: &gpui_kit::App) -> bool {
        self.draft(cx) != self.base || !self.password(cx).is_empty()
    }

    /// What is typed at the moment.
    pub(super) fn draft(&self, cx: &gpui_kit::App) -> Draft {
        let text = |state: &Entity<FieldState>| state.read(cx).value().to_string();
        Draft {
            name: text(&self.name),
            host: text(&self.host),
            port: text(&self.port),
            user: text(&self.user),
            login: self.login,
            ask: self.ask,
            key: self.key.clone(),
            local_dir: self.local_dir.clone(),
            remote_dir: text(&self.remote_dir),
            ignore: text(&self.ignore),
        }
    }

    pub(super) fn password(&self, cx: &gpui_kit::App) -> String {
        self.password.read(cx).value().to_string()
    }

    fn fill(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Servers>) {
        self.base = draft.clone();
        let values = [
            (&self.name, draft.name),
            (&self.host, draft.host),
            (&self.port, draft.port),
            (&self.user, draft.user),
            (&self.password, String::new()),
            (&self.remote_dir, draft.remote_dir),
            (&self.ignore, draft.ignore),
        ];
        for (state, value) in values {
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.login = draft.login;
        self.ask = draft.ask;
        self.key = draft.key;
        self.local_dir = draft.local_dir;
        self.error = None;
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
        self.hint_password(saved_password, window, cx);
    }

    /// Back to an empty form for a new connection.
    pub(super) fn reset(&mut self, window: &mut Window, cx: &mut Context<Servers>) {
        self.fill(Draft::default(), window, cx);
        self.editing = None;
        self.hint_password(false, window, cx);
    }

    /// An empty password field means "leave the saved one alone".
    fn hint_password(&self, saved: bool, window: &mut Window, cx: &mut Context<Servers>) {
        let hint = if saved { strings::PASSWORD_KEPT } else { "" };
        self.password
            .update(cx, |state, cx| state.set_placeholder(hint, window, cx));
    }
}

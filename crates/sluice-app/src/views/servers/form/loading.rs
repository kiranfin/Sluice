//! Putting a saved server, a copy of one or nothing into the form.

use gpui_kit::{Context, Window};
use sluice_core::ServerProfile;

use super::{Form, protocol_choice};
use crate::{
    strings,
    views::servers::{Servers, commands::CommandFields, draft::Draft, folders::PairFields},
};

impl Form {
    pub(in crate::views::servers) fn load(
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
    pub(in crate::views::servers) fn load_copy(
        &mut self,
        original: ServerProfile,
        saved_password: bool,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        let mut draft = Draft {
            name: strings::copy_name(&original.name),
            ..Draft::of(&original)
        };
        // Two servers that send the same folders by themselves would only fight.
        draft.ticks.upload_on_save = false;
        self.fill(draft, window, cx);
        self.editing = None;
        self.shown = None;
        self.copy_of = Some(original);
        self.hint_password(saved_password, window, cx);
    }

    /// Back to an empty form for a new connection.
    pub(in crate::views::servers) fn reset(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        self.fill(Draft::default(), window, cx);
        self.editing = None;
        self.shown = None;
        self.hint_password(false, window, cx);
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
        let commands = draft.commands.iter();
        self.commands = commands
            .map(|command| CommandFields::new(command, window, cx))
            .collect();
        self.after = draft.after_upload;
        self.ticks = draft.ticks;
        self.copy_of = None;
        self.error = None;
        self.protocols = protocol_choice(draft.protocol, window, cx);
        self.hint_port(draft.protocol, window, cx);
        // After the commands are in the form, which only the whole view can be asked about.
        cx.defer_in(window, Servers::refresh_after_choice);
    }

    /// Writes what the form holds in words anew, for another language.
    pub(in crate::views::servers) fn say_anew(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) {
        self.hint_password(self.password_saved, window, cx);
        self.protocols = protocol_choice(self.protocol, window, cx);
    }

    /// An empty password field means "leave the saved one alone".
    fn hint_password(&mut self, saved: bool, window: &mut Window, cx: &mut Context<Servers>) {
        self.password_saved = saved;
        let hint = if saved {
            strings::PASSWORD_KEPT.get()
        } else {
            ""
        };
        self.password
            .update(cx, |state, cx| state.set_placeholder(hint, window, cx));
    }
}

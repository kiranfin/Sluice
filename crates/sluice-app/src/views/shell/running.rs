//! What runs for a server: its commands, with the question before one runs on a live server,
//! and upload on save.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, IntoElement as _,
    ParentElement as _, Styled as _, Window, div, px,
};
use sluice_core::{Protocol, ServerCommand};

use super::{Shell, after_upload::AfterUpload, dock::Lower, output::Shown};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, mono_box},
    model::{Catalog, Phase, Request, Runs, Saves, Session, Transfers},
    services::Services,
    strings, theme,
};

/// Room for a command line in the question.
const QUESTION_WIDTH: f32 = 520.;

/// What the window keeps for server commands and upload on save.
pub(super) struct Running {
    pub(super) runs: Entity<Runs>,
    /// Which run the output tab shows.
    pub(super) shown: Shown,
    /// The command after upload of each server.
    pub(super) after: AfterUpload,
    /// The linked folders whose saved files go up.
    pub(super) saves: Entity<Saves>,
    /// The command that waits for an answer, on a live server.
    asking: Option<Start>,
    focus: FocusHandle,
}

/// A command that is about to start.
struct Start {
    session: Entity<Session>,
    request: Request,
}

impl Running {
    pub(super) fn new(
        services: &Services,
        catalog: &Entity<Catalog>,
        transfers: &Entity<Transfers>,
        cx: &mut Context<Shell>,
    ) -> Self {
        let runs = cx.new(|_| Runs::default());
        cx.observe(&runs, |_, _, cx| cx.notify()).detach();
        Shell::follow_run_end(&runs, cx);
        let watcher = Arc::clone(&services.watcher);
        let saves = cx.new(|cx| Saves::new(watcher, catalog.clone(), transfers.clone(), cx));
        cx.observe(&saves, |_, _, cx| cx.notify()).detach();
        Self {
            runs,
            shown: Shown::default(),
            after: AfterUpload::default(),
            saves,
            asking: None,
            focus: cx.focus_handle(),
        }
    }
}

impl Shell {
    /// The commands of the front tab's server, if they can run right now.
    pub(super) fn server_commands<'a>(&self, cx: &'a App) -> &'a [ServerCommand] {
        let session = self.tabs.front().session.read(cx);
        let server = session.server(cx).filter(|_| session.is_live());
        let server = server.filter(|server| server.protocol == Protocol::Sftp);
        server.map_or(&[], |server| &server.commands)
    }

    /// Runs a command on the server of the front tab, after asking if that is a live one.
    pub(super) fn run_command(
        &mut self,
        command: ServerCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.tabs.front().session.clone();
        let Some(server) = session.read(cx).server(cx) else {
            return;
        };
        let request = Request {
            server: server.id.clone(),
            folder: server.command_folder(&command),
            command,
        };
        let production = server.production;
        let runs = self.running.runs.read(cx);
        if runs.is_running(&request.server, &request.command) {
            let name = strings::already_running(&request.command.name);
            let files = &self.tabs.front().files;
            return files.update(cx, |files, cx| files.say(name, None, cx));
        }
        if !production {
            return self.start_run(&session, request, cx);
        }
        self.running.asking = Some(Start { session, request });
        let focus = self.running.focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// Starts the command and shows its output.
    fn start_run(&mut self, session: &Entity<Session>, request: Request, cx: &mut Context<Self>) {
        let session = session.read(cx);
        // While the question waited, the connection may have ended or another server chosen.
        let Phase::Connected(files) = session.phase() else {
            return;
        };
        if session.chosen() != Some(&request.server) {
            return;
        }
        let files = Arc::clone(files);
        let server = request.server.clone();
        let follower = self.follower(&server, cx);
        if follower.is_some_and(|one| one.id == request.command.id) {
            self.running.after.take_offer_back(&server);
        }
        let runs = &self.running.runs;
        if let Some(id) = runs.update(cx, |runs, cx| runs.start(request, files, cx)) {
            self.running.shown.choose(server, id);
            self.open_lower(Lower::Output, cx);
        }
    }

    fn answer_run(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(start) = self.running.asking.take() else {
            return;
        };
        self.give_back_keyboard(window, cx);
        if yes {
            self.start_run(&start.session, start.request, cx);
        }
        cx.notify();
    }

    /// The question before a command runs on a live server.
    pub(super) fn run_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Start { request, .. } = self.running.asking.as_ref()?;
        let server = self.catalog.read(cx).server(&request.server)?.name.clone();
        let title = strings::run_title(&request.command.name, &server);
        let confirm = ActionButton::new("dialog-confirm", strings::RUN_COMMAND, ButtonKind::Danger)
            .on_click(cx.listener(|this, _, window, cx| this.answer_run(true, window, cx)));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.answer_run(false, window, cx)));
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.running.focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer_run(false, window, cx));
        });
        let folder = request.folder.as_ref();
        let folder = folder.map_or(strings::HOME_ON_SERVER.get(), |folder| folder.as_str());
        let muted = theme::current(cx).colors.muted;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(div().text_color(muted).child(strings::live_body(&server)))
            .child(fact(strings::COMMAND_LINE.get(), &request.command.line, cx))
            .child(fact(strings::COMMAND_FOLDER.get(), folder, cx));
        let dialog = dialog.width(QUESTION_WIDTH).live(true).child(body);
        Some(dialog.buttons([confirm, cancel]).into_any_element())
    }
}

/// One thing the question says about the command, under its name.
fn fact(name: &'static str, value: &str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(div().text_size(px(12.)).text_color(muted).child(name))
        .child(mono_box(value.to_owned(), cx))
        .into_any_element()
}

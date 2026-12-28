//! The command after upload: it runs once all uploads of a server have arrived, and the
//! status bar says how that went or why it did not run.

use std::{collections::HashMap, sync::Arc, time::Duration};

use gpui_kit::{Context, Entity, Task, Window};
use sluice_core::{Aftermath, Due, ServerCommand, ServerId};
use sluice_remote::RemoteFs;

use super::{Shell, dock::Lower};
use crate::{
    model::{Finished, Phase, Request, Runs, Transfers, UploadEnded},
    strings,
};

/// How long it stays quiet after an upload before it counts as the last one, so that several
/// quick ones lead to one run.
const QUIET: Duration = Duration::from_secs(1);
/// How long the word about a good run stays.
const PRAISE: Duration = Duration::from_secs(6);

/// What the window keeps about it, for each server that has been uploaded to.
#[derive(Default)]
pub(super) struct AfterUpload {
    servers: HashMap<ServerId, Follow>,
}

#[derive(Default)]
struct Follow {
    rule: Aftermath,
    /// Waits for the quiet; replaced, and so cancelled, by every further upload.
    quiet: Option<Task<()>>,
    said: Option<Said>,
}

/// What the status bar has to say about the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Said {
    /// Everything is there, a click runs it.
    Offer,
    /// Files are missing, a click runs it anyway.
    Missing(usize),
    /// This run of it goes on.
    Running(u64),
    /// It ended well.
    Done(u64),
    /// It did not.
    Failed(u64),
}

impl AfterUpload {
    pub(super) fn said(&self, server: &ServerId) -> Option<Said> {
        self.servers.get(server)?.said
    }

    fn say(&mut self, server: &ServerId, said: Option<Said>) {
        self.servers.entry(server.clone()).or_default().said = said;
    }

    /// The command was started by hand, so there is nothing left to offer.
    pub(super) fn take_offer_back(&mut self, server: &ServerId) {
        if matches!(self.said(server), Some(Said::Offer | Said::Missing(_))) {
            self.say(server, None);
        }
    }
}

impl Shell {
    /// Follows the uploads and the commands, which together decide what happens.
    pub(super) fn follow_uploads(
        transfers: &Entity<Transfers>,
        runs: &Entity<Runs>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe(transfers, |this, _, ended: &UploadEnded, cx| {
            this.uploaded(&ended.0, cx);
        })
        .detach();
        cx.subscribe_in(runs, window, |this, _, finished: &Finished, window, cx| {
            this.followed_run_ended(finished, window, cx);
        })
        .detach();
    }

    /// The command that follows uploads to `server`, as it is saved now.
    pub(super) fn follower(&self, server: &ServerId, cx: &gpui_kit::App) -> Option<ServerCommand> {
        let profile = self.catalog.read(cx).server(server)?;
        profile.command_after_upload().cloned()
    }

    fn uploaded(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        if self.follower(server, cx).is_none() {
            return;
        }
        let follow = self.running.after.servers.entry(server.clone());
        follow.or_default().rule.uploaded();
        self.wait_for_quiet(server, cx);
    }

    fn wait_for_quiet(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(follow) = self.running.after.servers.get_mut(server) else {
            return;
        };
        let server = server.clone();
        follow.quiet = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(QUIET).await;
            // The window is gone, so nobody waits for the command.
            this.update(cx, |this, cx| this.decide_follower(&server, cx))
                .ok();
        }));
    }

    fn decide_follower(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(command) = self.follower(server, cx) else {
            self.running.after.servers.remove(server);
            return;
        };
        let mut uploads = self.transfers.read(cx).uploads_of(server);
        // A saved file that stayed here has not arrived either.
        uploads.missing += self.running.saves.read(cx).held_back(server);
        let busy = self.running.runs.read(cx).is_running(server, &command);
        let Some(follow) = self.running.after.servers.get_mut(server) else {
            return;
        };
        match follow.rule.due(uploads, busy) {
            None => return,
            Some(Due::Missing(missing)) => follow.said = Some(Said::Missing(missing)),
            Some(Due::Run) => {
                // A live server never runs it by itself.
                let profile = self.catalog.read(cx).server(server);
                let live = profile.is_some_and(|profile| profile.production);
                let started = !live && self.start_follower(server, command, cx);
                if !started {
                    self.running.after.say(server, Some(Said::Offer));
                }
            }
        }
        cx.notify();
    }

    /// A connection of any tab to this server.
    fn connection_to(&self, server: &ServerId, cx: &gpui_kit::App) -> Option<Arc<dyn RemoteFs>> {
        let connected = |tab: &super::tabs::Tab| {
            let session = tab.session.read(cx);
            match session.phase() {
                Phase::Connected(files) if session.chosen() == Some(server) => {
                    Some(Arc::clone(files))
                }
                _ => None,
            }
        };
        self.tabs.list.iter().find_map(connected)
    }

    /// Starts it without opening the lower area. Whether it did.
    fn start_follower(
        &mut self,
        server: &ServerId,
        command: ServerCommand,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(files) = self.connection_to(server, cx) else {
            return false;
        };
        let Some(profile) = self.catalog.read(cx).server(server) else {
            return false;
        };
        let request = Request {
            server: server.clone(),
            folder: profile.command_folder(&command),
            command,
        };
        let runs = &self.running.runs;
        let Some(id) = runs.update(cx, |runs, cx| runs.start(request, files, cx)) else {
            return false;
        };
        self.running.shown.choose(server.clone(), id);
        self.running.after.say(server, Some(Said::Running(id)));
        true
    }

    /// The button of the status bar; the click is all the confirmation a live server needs.
    pub(super) fn run_follower(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let Some(command) = self.follower(server, cx) else {
            return;
        };
        let name = command.name.clone();
        if !self.start_follower(server, command, cx) {
            let running = strings::already_running(&name);
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.say(running, None, cx));
        }
        cx.notify();
    }

    fn followed_run_ended(
        &mut self,
        finished: &Finished,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let server = &finished.server;
        if self.running.after.said(server) == Some(Said::Running(finished.id)) {
            let run = self.running.runs.read(cx).get(finished.id);
            let said = match run {
                _ if finished.good => Some(Said::Done(finished.id)),
                // Whoever stopped it knows.
                Some(run) if run.stopped => None,
                _ => Some(Said::Failed(finished.id)),
            };
            self.running.after.say(server, said);
            match said {
                Some(Said::Done(id)) => Self::forget_praise(server.clone(), id, cx),
                Some(Said::Failed(id)) => self.show_follower(server, id, window, cx),
                _ => {}
            }
            cx.notify();
        }
        // What was uploaded while it ran is due now.
        self.wait_for_quiet(server, cx);
    }

    fn forget_praise(server: ServerId, run: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PRAISE).await;
            let forget = |this: &mut Self, cx: &mut Context<Self>| {
                if this.running.after.said(&server) == Some(Said::Done(run)) {
                    this.running.after.say(&server, None);
                    cx.notify();
                }
            };
            // Nothing to forget once the window is gone.
            this.update(cx, forget).ok();
        })
        .detach();
    }

    /// Opens the output of the run, if its server is in front.
    pub(super) fn show_follower(
        &mut self,
        server: &ServerId,
        run: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.chosen_in_front(server, cx) {
            return;
        }
        self.give_up_terminal(window, cx);
        self.running.shown.choose(server.clone(), run);
        self.open_lower(Lower::Output, cx);
    }
}

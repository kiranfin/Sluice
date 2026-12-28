//! Closing and disconnecting a tab, and the question before something would be lost with it
//! or with the whole window.

use gpui_kit::{AnyElement, Context, IntoElement as _, SharedString, Styled as _, Window};
use sluice_core::ServerId;

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    model::{ArchiveRun, ArchiveWork, Edit, Phase, Session, Transfers},
    strings, theme,
    views::editor::EditorView,
};

/// What the user does with a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leave {
    Close,
    Disconnect,
}

/// What is about to happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum About {
    Tab(u64, Leave),
    Quit,
}

/// The question that waits for an answer.
pub(super) struct Closing {
    about: About,
    body: SharedString,
    /// Set if a job on a server would be broken off; then whether that server is a live one.
    job: Option<bool>,
}

/// Why closing or quitting asks while this job runs.
pub(super) fn job_reason(run: &ArchiveRun) -> String {
    let task = &run.task;
    let unpacking = task.work == ArchiveWork::Unpack;
    strings::archiving_still(&task.archive, unpacking, &task.server_name)
}

impl Shell {
    /// How many transfers would be cancelled with the tab: those of its server, if no other
    /// tab has it.
    fn lost_transfers(&self, index: usize, cx: &Context<Self>) -> usize {
        let Some(server) = self.tabs.list[index].session.read(cx).chosen() else {
            return 0;
        };
        let holds = |tab: &&super::tabs::Tab| tab.session.read(cx).chosen() == Some(server);
        if self.tabs.list.iter().filter(holds).count() > 1 {
            return 0;
        }
        self.transfers.read(cx).active_for(server)
    }

    /// The server of a tab whose edits and commands end with it, because no other tab is
    /// connected to it.
    fn connected_alone(&self, index: usize, cx: &Context<Self>) -> Option<ServerId> {
        let server = self.tabs.list[index].session.read(cx).chosen()?.clone();
        let other = self.tabs.list.iter().enumerate().any(|(at, tab)| {
            let session = tab.session.read(cx);
            at != index
                && session.chosen() == Some(&server)
                && matches!(session.phase(), Phase::Connected(_))
        });
        (!other).then_some(server)
    }

    /// Why the user is asked before this is done.
    fn reasons(&self, index: usize, how: Leave, cx: &Context<Self>) -> Vec<String> {
        let mut reasons = Vec::new();
        if how == Leave::Close {
            let transfers = self.lost_transfers(index, cx);
            if transfers > 0 {
                reasons.push(strings::close_while_transferring(transfers));
            }
            if self.tabs.list[index].files.read(cx).is_changing() {
                reasons.push(strings::CLOSE_WHILE_CHANGING.into());
            }
        }
        if let Some(server) = self.connected_alone(index, cx) {
            let edits = self.edits.read(cx);
            let names: Vec<&str> = edits.open_on(&server).map(Edit::name).collect();
            if !names.is_empty() {
                reasons.push(strings::leave_while_editing(&names));
            }
            let commands = self.running.runs.read(cx).running_on(&server);
            if commands > 0 {
                reasons.push(strings::leave_while_running(commands));
            }
            reasons.extend(self.archives.read(cx).of(&server).map(job_reason));
        }
        reasons
    }

    /// Closes or disconnects a tab, after asking if something is under way in it.
    pub(super) fn leave(
        &mut self,
        index: usize,
        how: Leave,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.list.get(index) else {
            return;
        };
        let id = tab.id;
        let reasons = self.reasons(index, how, cx);
        if reasons.is_empty() {
            return self.finish_leave(index, how, window, cx);
        }
        self.ask(About::Tab(id, how), &reasons, window, cx);
    }

    /// Opens the question, which `reasons` explain.
    pub(super) fn ask(
        &mut self,
        about: About,
        reasons: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.closing = Some(Closing {
            about,
            body: reasons.join(" ").into(),
            job: self.broken_off(about, cx),
        });
        let focus = self.closing_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// Whether a job would be broken off, and then whether it runs on a live server.
    fn broken_off(&self, about: About, cx: &Context<Self>) -> Option<bool> {
        let archives = self.archives.read(cx);
        let live = |run: &ArchiveRun| {
            let server = self.catalog.read(cx).server(&run.task.server);
            server.is_some_and(|server| server.production)
        };
        match about {
            About::Quit => {
                let mut runs = archives.all().peekable();
                runs.peek()?;
                Some(runs.any(live))
            }
            About::Tab(id, _) => {
                let server = self.connected_alone(self.tabs.position(id)?, cx)?;
                archives.of(&server).map(live)
            }
        }
    }

    /// Gives up the connection of a tab without asking.
    pub(super) fn disconnect_tab(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(index) = self.tabs.position(id) {
            self.end_work(index, cx);
            let session = &self.tabs.list[index].session;
            session.update(cx, Session::disconnect);
        }
        cx.notify();
    }

    /// Ends what needs the connection of the tab: edits, commands, logs and jobs.
    fn end_work(&mut self, index: usize, cx: &mut Context<Self>) {
        self.editor.update(cx, EditorView::keep_draft);
        if let Some(server) = self.connected_alone(index, cx) {
            self.edits
                .update(cx, |edits, cx| edits.end_for(&server, cx));
            self.running
                .runs
                .update(cx, |runs, cx| runs.stop_for(&server, cx));
            self.following
                .logs
                .update(cx, |logs, cx| logs.close_for(&server, cx));
            self.archives
                .update(cx, |archives, cx| archives.stop(&server, cx));
        }
    }

    fn finish_leave(
        &mut self,
        index: usize,
        how: Leave,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if how == Leave::Disconnect {
            return self.disconnect_tab(self.tabs.list[index].id, cx);
        }
        let server = self.tabs.list[index].session.read(cx).chosen().cloned();
        let lost = self.lost_transfers(index, cx) > 0;
        if let Some(server) = server.filter(|_| lost) {
            self.transfers.update(cx, |transfers: &mut Transfers, cx| {
                transfers.cancel_for(&server, cx);
            });
        }
        self.end_work(index, cx);
        self.drop_tab(index, window, cx);
    }

    /// The answer to the question.
    fn answer_close(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(closing) = self.closing.take() else {
            return;
        };
        match closing.about {
            About::Quit if yes => self.clear_up_and_quit(cx),
            About::Quit => {
                self.give_up_setup(cx);
                self.give_back_keyboard(window, cx);
            }
            About::Tab(id, how) => {
                if let Some(index) = self.tabs.position(id).filter(|_| yes) {
                    self.finish_leave(index, how, window, cx);
                }
                // Closing a tab has moved the keyboard already; otherwise it goes back.
                if !yes || how == Leave::Disconnect {
                    self.give_back_keyboard(window, cx);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn give_back_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor.read(cx).on_screen(cx) {
            return self
                .editor
                .update(cx, |editor, cx| editor.take_keyboard(window, cx));
        }
        let files = &self.tabs.front().files;
        files.update(cx, |files, cx| files.take_keyboard(window, cx));
    }

    /// Heading and button of the question.
    fn closing_wording(
        &self,
        about: About,
        cx: &Context<Self>,
    ) -> Option<(SharedString, &'static str)> {
        let About::Tab(id, how) = about else {
            return Some((strings::QUIT_TITLE.into(), strings::QUIT.get()));
        };
        let name = self.tab_name(self.tabs.position(id)?, cx);
        Some(match how {
            Leave::Close => (strings::close_title(&name).into(), strings::CLOSE_TAB.get()),
            Leave::Disconnect => (
                strings::disconnect_title(&name).into(),
                strings::DISCONNECT.get(),
            ),
        })
    }

    /// The dialog, while a question waits.
    pub(super) fn closing_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let closing = self.closing.as_ref()?;
        let (title, label) = self.closing_wording(closing.about, cx)?;
        let body = said(closing.body.clone()).text_color(theme::current(cx).colors.muted);
        let (label, keep) = match (closing.job, closing.about) {
            (None, _) => (label, strings::CANCEL.get()),
            (Some(_), About::Quit) => (strings::STOP_AND_QUIT.get(), strings::KEEP_OPEN.get()),
            (Some(_), About::Tab(_, Leave::Close)) => {
                (strings::STOP_AND_CLOSE.get(), strings::KEEP_OPEN.get())
            }
            (Some(_), About::Tab(_, Leave::Disconnect)) => {
                (strings::STOP_AND_DISCONNECT.get(), strings::KEEP_OPEN.get())
            }
        };
        let confirm = ActionButton::new("dialog-confirm", label, ButtonKind::Danger)
            .on_click(cx.listener(|this, _, window, cx| this.answer_close(true, window, cx)));
        let cancel = ActionButton::new("dialog-cancel", keep, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.answer_close(false, window, cx)));
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.closing_focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer_close(false, window, cx));
        });
        Some(
            dialog
                .live(closing.job == Some(true))
                .child(body)
                .buttons([confirm, cancel])
                .into_any_element(),
        )
    }
}

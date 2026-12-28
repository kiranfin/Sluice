//! Quitting. Nothing that is under way is cut off without the user's word, and what is cut
//! off then gets a moment to clear up behind itself.

use std::time::Duration;

use gpui_kit::{Context, Window};

use super::{
    Shell,
    closing::{About, job_reason},
};
use crate::{
    model::{Archives, Edit, Edits, Runs, Transfers},
    strings,
    views::editor::EditorView,
    window_place,
};

/// The longest a cancelled transfer may take before Sluice quits anyway, so that a server
/// that does not answer cannot keep it open.
const CLEAR_UP_LIMIT: Duration = Duration::from_secs(5);
/// How often it is looked whether everything has ended.
const CLEAR_UP_STEP: Duration = Duration::from_millis(100);

/// How far quitting has come.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Quitting {
    #[default]
    No,
    ClearingUp,
    Ready,
}

impl Shell {
    /// Routes the close button and Alt+F4 through the question.
    pub(super) fn guard_closing(window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            // The shell is gone when the window closes; then nothing is left to lose.
            view.update(cx, |this, cx| this.may_quit(window, cx))
                .unwrap_or(true)
        });
    }

    /// Quits, after asking if something would be lost with it.
    pub(super) fn quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.may_quit(window, cx) {
            cx.quit();
        }
    }

    /// Whether the window may close now. Otherwise the user is asked first.
    fn may_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.quitting {
            Quitting::Ready => return true,
            Quitting::ClearingUp => return false,
            Quitting::No => {}
        }
        // Now, because a quit that has to clear up first ends without the window at hand.
        self.remember_window(window, cx);
        // What was just typed is kept before anything is asked.
        self.editor.update(cx, EditorView::keep_draft);
        let reasons = self.quit_reasons(cx);
        if reasons.is_empty() {
            self.hand_over_setup(cx);
            return true;
        }
        self.ask(About::Quit, &reasons, window, cx);
        false
    }

    /// Saves where the window is, for the next start.
    fn remember_window(&self, window: &Window, cx: &mut Context<Self>) {
        let place = window_place::of(window, cx);
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(move |settings| settings.window = Some(place), cx);
        });
    }

    fn quit_reasons(&self, cx: &Context<Self>) -> Vec<String> {
        let mut reasons = Vec::new();
        let transfers = self.transfers.read(cx).active();
        if transfers > 0 {
            reasons.push(strings::close_while_transferring(transfers));
        }
        if self.is_changing(cx) {
            reasons.push(strings::CLOSE_WHILE_CHANGING.into());
        }
        let unsent: Vec<&str> = self.edits.read(cx).unsent().map(Edit::name).collect();
        if !unsent.is_empty() {
            reasons.push(strings::quit_while_unsent(&unsent));
        }
        let unsaved = self.edits.read(cx).unsaved_local();
        if !unsaved.is_empty() {
            reasons.push(strings::quit_while_unsaved(&unsaved));
        }
        let commands = self.running.runs.read(cx).running();
        if commands > 0 {
            reasons.push(strings::leave_while_running(commands));
        }
        reasons.extend(self.archives.read(cx).all().map(job_reason));
        reasons
    }

    /// Whether something on a server is being changed in any tab.
    fn is_changing(&self, cx: &Context<Self>) -> bool {
        let mut tabs = self.tabs.list.iter();
        tabs.any(|tab| tab.files.read(cx).is_changing())
    }

    fn is_busy(&self, cx: &Context<Self>) -> bool {
        self.transfers.read(cx).active() > 0
            || self.edits.read(cx).is_copying()
            || self.is_changing(cx)
            || self.running.runs.read(cx).running() > 0
            || self.archives.read(cx).running() > 0
    }

    /// Cancels what runs and quits once it has ended.
    pub(super) fn clear_up_and_quit(&mut self, cx: &mut Context<Self>) {
        self.quitting = Quitting::ClearingUp;
        self.transfers.update(cx, Transfers::cancel_all);
        self.edits.update(cx, Edits::cancel_copying);
        self.running.runs.update(cx, Runs::stop_all);
        self.archives.update(cx, Archives::stop_all);
        cx.spawn(async move |this, cx| {
            let steps = CLEAR_UP_LIMIT.as_millis() / CLEAR_UP_STEP.as_millis();
            for _ in 0..steps {
                let busy = this.update(cx, |this, cx| this.is_busy(cx));
                if !matches!(busy, Ok(true)) {
                    break;
                }
                cx.background_executor().timer(CLEAR_UP_STEP).await;
            }
            // The shell is gone only if the window already is.
            this.update(cx, |this, cx| {
                this.quitting = Quitting::Ready;
                this.hand_over_setup(cx);
                cx.quit();
            })
            .ok();
        })
        .detach();
    }
}

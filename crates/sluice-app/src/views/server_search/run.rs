//! Asking the server and taking in what it reports.

use gpui_kit::{Context, Focusable as _, Task, Window};
use sluice_core::{IgnoreRules, LookIn, SearchQuestion};
use sluice_remote::{RemoteError, SearchEnd, SearchEvent, SearchReport, Searching};

use super::{ServerSearchView, Stage};
use crate::{
    model::{Findings, Phase},
    strings,
};

impl ServerSearchView {
    fn question(&self, cx: &Context<Self>) -> SearchQuestion {
        SearchQuestion {
            text: self.field.read(cx).value().to_string(),
            look_in: self.look_in,
            case_matters: self.switches.case_matters,
            left_out: if self.switches.with_ignored {
                IgnoreRules::parse("")
            } else {
                self.ignored.clone()
            },
        }
    }

    /// Starts a search for what is in the field, in place of the last one.
    pub(super) fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let question = self.question(cx);
        if question.is_empty() {
            return;
        }
        self.forget();
        self.asked = Some(question.clone());
        let Phase::Connected(files) = self.session.read(cx).phase() else {
            self.stage = Stage::Lost;
            return cx.notify();
        };
        let searching = files.search(self.place.folder.clone(), question);
        self.stage = Stage::Running;
        self.work = Some(Self::read(searching, window, cx));
        // The button that started it may be gone by now.
        if !self.field.read(cx).focus_handle(cx).is_focused(window) {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn forget(&mut self) {
        self.work = None;
        self.found = Findings::default();
        self.refused = 0;
        self.current = None;
        self.stage = Stage::Before;
    }

    fn read(mut searching: Searching, window: &Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            while let Some(first) = searching.next().await {
                // What has arrived meanwhile is taken in at once, and drawn once.
                let more = std::iter::from_fn(|| searching.waiting());
                let events: Vec<SearchEvent> = std::iter::once(first).chain(more).collect();
                // The view is gone when the tab closes; then nobody waits for this.
                let running = this.update_in(cx, |this, window, cx| this.take(events, window, cx));
                if !matches!(running, Ok(true)) {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                this.stage = Stage::Lost;
                cx.notify();
            })
            .ok();
        })
    }

    /// Takes in what the search reports; `false` once it has ended.
    fn take(
        &mut self,
        events: Vec<SearchEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        cx.notify();
        for event in events {
            match event {
                SearchEvent::NamesOnly => self.no_commands = true,
                SearchEvent::Hit(hit) => self.found.add(hit),
                SearchEvent::Ended(report) => {
                    self.ended(report, window, cx);
                    return false;
                }
            }
        }
        true
    }

    fn ended(&mut self, report: SearchReport, window: &mut Window, cx: &mut Context<Self>) {
        self.refused = report.refused;
        self.stage = match report.end {
            SearchEnd::Complete => Stage::Done,
            SearchEnd::Full => Stage::Full,
            SearchEnd::NeedsShell => {
                // Back to the start, where the line about names only explains why.
                self.set_look_in(LookIn::Names, window, cx);
                Stage::Before
            }
            SearchEnd::Failed(RemoteError::Disconnected) => Stage::Lost,
            SearchEnd::Failed(error) => Stage::Failed(strings::remote_error(&error)),
        };
    }

    /// Ends the running search and keeps what it has found.
    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        self.work = None;
        self.stage = Stage::Stopped;
        cx.notify();
    }
}

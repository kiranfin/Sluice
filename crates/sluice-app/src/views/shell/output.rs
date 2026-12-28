//! The output tab of the lower area: the runs of the server in front.

use std::collections::HashMap;

use gpui_kit::{
    AnyElement, App, ClickEvent, ClipboardItem, Context, InteractiveElement as _, IntoElement as _,
    ListState, ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{Protocol, ServerId};
use sluice_remote::Finish;

use super::{Shell, queue::tool};
use crate::{
    components::{
        ActionButton, ButtonKind, MenuLine, OpenMenu, OutputRow, output_list, output_said,
        output_state,
    },
    format,
    model::{Run, RunState, Runs},
    strings, theme,
};

/// Which run is on screen and where its list stands.
pub(super) struct Shown {
    /// The run the user picked of each server; without one it is the newest.
    chosen: HashMap<ServerId, u64>,
    /// The run the list is for.
    run: Option<u64>,
    list: ListState,
    /// The output lines the list knows about, and how many were gone then.
    lines: usize,
    dropped: usize,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            chosen: HashMap::new(),
            run: None,
            list: output_state(0),
            lines: 0,
            dropped: 0,
        }
    }
}

impl Shown {
    pub(super) fn choose(&mut self, server: ServerId, run: u64) {
        self.chosen.insert(server, run);
    }

    fn of<'a>(&self, runs: &'a Runs, server: &'a ServerId) -> Option<&'a Run> {
        let chosen = self.chosen.get(server).and_then(|&id| runs.get(id));
        let mut newest = runs.of(server);
        chosen.or_else(|| newest.next())
    }

    /// Tells the list what has changed since it was drawn last.
    fn sync(&mut self, run: &Run) {
        let (lines, dropped) = (run.output.len(), run.output.dropped());
        // The line above the output, and one that says something about the run.
        let rows = 1 + lines + usize::from(note(run).is_some());
        if self.run == Some(run.id) {
            let gone = (dropped - self.dropped).min(self.lines);
            self.list.splice(1..1 + gone, 0);
            // The last known line may have grown.
            let kept = (self.lines - gone).saturating_sub(1).min(lines);
            let known = self.list.item_count();
            if known != rows || lines + dropped != self.lines + self.dropped {
                self.list.splice(1 + kept..known, rows - 1 - kept);
            }
        } else {
            self.run = Some(run.id);
            self.list = output_state(rows);
        }
        self.lines = lines;
        self.dropped = dropped;
    }
}

impl Shell {
    /// Whether the front tab's server can have runs.
    pub(super) fn offers_output(&self, cx: &App) -> bool {
        let session = self.tabs.front().session.read(cx);
        session
            .server(cx)
            .is_some_and(|server| server.protocol == Protocol::Sftp)
    }

    /// The run the output tab has on screen.
    fn shown_run<'a>(&self, cx: &'a App) -> Option<&'a Run> {
        let server = self.tabs.front().session.read(cx).chosen()?;
        self.running.shown.of(self.running.runs.read(cx), server)
    }

    /// Before drawing: the list learns what the run has written.
    pub(super) fn sync_output(&mut self, cx: &App) {
        let server = self.tabs.front().session.read(cx).chosen();
        let runs = self.running.runs.read(cx);
        let run = server.and_then(|server| self.running.shown.of(runs, server));
        if let Some(run) = run {
            self.running.shown.sync(run);
        }
    }

    /// The rows of the run on screen, or what stands there before anything ran.
    pub(super) fn output_body(&self, cx: &App) -> AnyElement {
        let Some(run) = self.shown_run(cx) else {
            return output_said(strings::NOTHING_RAN, cx);
        };
        let (id, runs) = (run.id, self.running.runs.clone());
        let row = move |index, cx: &App| row(runs.read(cx).get(id)?, index);
        output_list(self.running.shown.list.clone(), row, cx)
    }

    /// After the tabs: which run it is and how it stands.
    pub(super) fn output_lead(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(run) = self.shown_run(cx) else {
            return Vec::new();
        };
        let label = run_label(run);
        let now = cx.background_executor().now();
        let (state, mood) = state_of(run, run.took(now).as_secs());
        let colors = &theme::current(cx).colors;
        let color = match mood {
            Mood::Plain => colors.muted,
            Mood::Good => colors.ok,
            Mood::Bad => colors.bad,
            Mood::Care => colors.status_changed,
        };
        let choose = ActionButton::new("run-choose", label, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                this.choose_run(event, window, cx);
            }));
        let state = div()
            .pl(px(8.))
            .text_size(px(12.))
            .text_color(color)
            .child(state_text(state));
        vec![
            div().pl(px(8.)).child(choose).into_any_element(),
            state.into_any_element(),
        ]
    }

    /// The buttons at the right end.
    pub(super) fn output_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(run) = self.shown_run(cx) else {
            return Vec::new();
        };
        let (id, command, running) = (run.id, run.command.clone(), run.is_running());
        let empty = run.output.is_empty();
        let first = if running {
            tool("run-stop", strings::STOP_RUN.get()).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.running.runs.update(cx, |runs, cx| runs.stop(id, cx));
                },
            ))
        } else {
            // As it is saved now, should it have been changed since.
            let saved = self.server_commands(cx).iter();
            let current = saved.clone().find(|one| one.id == command.id);
            let command = current.cloned().unwrap_or(command);
            let live = self.tabs.front().session.read(cx).is_live();
            tool("run-again", strings::RUN_AGAIN.get())
                .enabled(live)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.run_command(command.clone(), window, cx);
                }))
        };
        let copy = tool("run-copy", strings::COPY_OUTPUT.get())
            .enabled(!empty)
            .on_click(cx.listener(move |this, _, _, cx| {
                let runs = this.running.runs.read(cx);
                if let Some(text) = runs.get(id).map(|run| run.output.text()) {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }));
        vec![first.into_any_element(), copy.into_any_element()]
    }

    /// The menu of the kept runs of the server.
    fn choose_run(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.shown_run(cx) else {
            return;
        };
        let (shown, server) = (shown.id, shown.server.clone());
        let runs = self.running.runs.read(cx);
        let entries: Vec<_> = runs
            .of(&server)
            .map(|run| (run.id, run_label(run)))
            .collect();
        let lines = entries
            .into_iter()
            .map(|(id, label)| {
                let server = server.clone();
                let pick = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                    this.running.shown.choose(server.clone(), id);
                    cx.notify();
                };
                MenuLine::Item(Self::item(label, pick, cx).checked(id == shown))
            })
            .collect();
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.context = None;
            cx.notify();
        };
        let at = event.position();
        // The button is near the bottom of the window.
        self.context = Some(OpenMenu::above(at.y - px(8.), lines, at, close, window, cx));
        cx.notify();
    }
}

fn state_text(state: String) -> AnyElement {
    div()
        .id("run-state")
        .test_support()
        .role(Role::Status)
        .aria_label(state.clone())
        .child(state)
        .into_any_element()
}

fn run_label(run: &Run) -> String {
    let at = format::clock(run.at, &TimeZone::system());
    format!("{}, {at}", run.command.name)
}

/// The row at `index`: what was run, then the output, then what is to be said about it.
fn row(run: &Run, index: usize) -> Option<OutputRow> {
    let Some(line) = index.checked_sub(1) else {
        let folder = run.folder.as_ref().map_or("~", |folder| folder.as_str());
        let command = format!("{folder} $ {}", run.command.line);
        return Some(OutputRow::Command(command.into()));
    };
    match run.output.line(line) {
        Some(line) => Some(OutputRow::Line {
            text: line.text.clone().into(),
            error: line.error,
        }),
        None => note(run),
    }
}

/// What the output itself does not say.
fn note(run: &Run) -> Option<OutputRow> {
    let empty = run.output.is_empty();
    let finish = match &run.state {
        RunState::Running => {
            return empty.then(|| OutputRow::Said(strings::NO_OUTPUT_YET.into()));
        }
        RunState::Refused(why) => return Some(OutputRow::Wrong(why.clone())),
        RunState::Ended(finish) => finish,
    };
    match finish {
        Finish::NoFolder => {
            let folder = run.folder.as_ref().map_or("~", |folder| folder.as_str());
            Some(OutputRow::Wrong(strings::no_folder(folder).into()))
        }
        Finish::NoCommands => Some(OutputRow::Wrong(strings::NO_COMMANDS.into())),
        Finish::Lost => Some(OutputRow::Warning(strings::LOST_WHILE_RUNNING.into())),
        Finish::Unknown if run.stopped => Some(OutputRow::Warning(strings::MAY_STILL_RUN.into())),
        Finish::Unknown => Some(OutputRow::Warning(strings::NO_END_TOLD.into())),
        Finish::Code(0) if empty => Some(OutputRow::Said(strings::NO_OUTPUT.into())),
        Finish::Code(_) | Finish::Signal(_) => None,
    }
}

/// How the state of a run is colored.
enum Mood {
    Plain,
    Good,
    Bad,
    Care,
}

fn state_of(run: &Run, seconds: u64) -> (String, Mood) {
    let said = |text: &str, mood| (text.to_owned(), mood);
    let finish = match &run.state {
        RunState::Running if run.stopped => return said(strings::STOPPING.get(), Mood::Plain),
        RunState::Running => return (strings::running_for(seconds), Mood::Plain),
        RunState::Refused(_) => return said(strings::NOT_RUN.get(), Mood::Bad),
        RunState::Ended(finish) => finish,
    };
    match finish {
        Finish::Code(0) => (strings::done_in(seconds), Mood::Good),
        Finish::Code(_) | Finish::Signal(_) if run.stopped => {
            said(strings::STOPPED.get(), Mood::Care)
        }
        Finish::Code(code) => (strings::failed_with(*code), Mood::Bad),
        Finish::Signal(signal) => (strings::ended_by(signal), Mood::Bad),
        Finish::Unknown if run.stopped => said(strings::STOP_UNSURE.get(), Mood::Care),
        Finish::Unknown => said(strings::END_UNKNOWN.get(), Mood::Care),
        Finish::Lost => said(strings::CONNECTION_GONE.get(), Mood::Bad),
        Finish::NoFolder | Finish::NoCommands => said(strings::NOT_RUN.get(), Mood::Bad),
    }
}

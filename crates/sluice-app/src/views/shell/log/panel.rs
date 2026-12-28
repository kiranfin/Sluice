//! What the log tab looks like: how the file stands, the line of tools, the lines and what
//! stands in their place or below them.

use gpui_kit::{
    AnyElement, App, ClickEvent, Context, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    base::TestSupportExt as _, div, px,
};
use sluice_core::{LevelFilter, LogRow, TailNote, marked};
use sluice_remote::Finish;

use super::super::{Shell, queue::tool};
use crate::{
    components::{
        ActionButton, ButtonKind, OutputRow, Segmented, TextField, output_list, output_offer,
    },
    model::{Log, LogState},
    strings, theme,
};

/// Room for what is typed to filter, and what a narrow window leaves of it at least.
const FILTER_WIDTH: f32 = 200.;
const FILTER_MIN: f32 = 90.;

impl Shell {
    /// After the tabs: how the file on screen stands.
    pub(in crate::views::shell) fn log_lead(&self, cx: &App) -> Vec<AnyElement> {
        let Some(log) = self.shown_log(cx) else {
            return Vec::new();
        };
        let (text, mood) = state_of(log);
        let colors = &theme::current(cx).colors;
        let color = match mood {
            Mood::Plain => colors.muted,
            Mood::Care => colors.status_changed,
            Mood::Bad => colors.bad,
        };
        let state = div()
            .id("log-state")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .pl(px(8.))
            .text_size(px(12.))
            .text_color(color)
            .child(text);
        vec![state.into_any_element()]
    }

    /// The tools of the log, its lines and, once it has ended, the way to follow it again.
    pub(in crate::views::shell) fn log_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(id) = self.shown_log(cx).map(|log| log.id) else {
            return div().into_any_element();
        };
        let bar = self.log_bar(id, cx);
        let foot = self.log_foot(id, cx);
        let lines = self.log_lines(id, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(bar)
            .child(div().flex_1().min_h_0().child(lines))
            .children(foot)
            .into_any_element()
    }

    fn root_offer(&self, id: u64, cx: &mut Context<Self>) -> AnyElement {
        let live = self.log_connection(cx).is_some();
        let follow = ActionButton::new("log-root", strings::FOLLOW_AS_ROOT, ButtonKind::Secondary)
            .icon("lock")
            .small()
            .enabled(live)
            .on_click(cx.listener(move |this, _, _, cx| this.follow_as_root(id, cx)));
        follow.into_any_element()
    }

    fn log_lines(&self, id: u64, cx: &mut Context<Self>) -> AnyElement {
        let logs = self.following.logs.clone();
        let Some(log) = logs.read(cx).get(id) else {
            return div().into_any_element();
        };
        // Notes alone leave the place to the words about how the file stands.
        if log.view.is_empty() || !log.view.has_lines() {
            let (words, offered) = (instead(log), offers_root(log));
            let offer = offered.then(|| self.root_offer(id, cx));
            return output_offer(words, offer, cx);
        }
        let row = move |index, cx: &App| row(logs.read(cx).get(id)?, index);
        output_list(self.following.list.clone(), row, cx)
    }

    fn log_bar(&self, id: u64, cx: &mut Context<Self>) -> AnyElement {
        let Some(log) = self.following.logs.read(cx).get(id) else {
            return div().into_any_element();
        };
        let (label, levels) = (log_label(log), log.view.filter().levels);
        let tools = self.log_tools(id, cx);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.))
            .px(px(9.))
            .pb(px(6.))
            .child(self.log_choices(label, levels, cx))
            .children(tools)
            .into_any_element()
    }

    /// What is shown: which log, filtered by which words and levels. In a narrow window
    /// the path and the field give way, so that the buttons beside them stay whole.
    fn log_choices(
        &self,
        label: String,
        levels: LevelFilter,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let choose = ActionButton::new("log-choose", label, ButtonKind::Secondary)
            .small()
            .shrinking()
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                this.choose_log(event, window, cx);
            }));
        let view = cx.entity();
        let options = [
            (LevelFilter::All, strings::LEVEL_ALL.get()),
            (LevelFilter::Problems, strings::LEVEL_PROBLEMS.get()),
            (LevelFilter::Errors, strings::LEVEL_ERRORS.get()),
        ];
        let segments = Segmented::new("log-levels", &options, levels, move |levels, _, cx| {
            view.update(cx, |this, cx| this.set_levels(levels, cx));
        });
        let field = TextField::new("log-filter", strings::LOG_FILTER, &self.following.field);
        let field = div()
            .w(px(FILTER_WIDTH))
            .min_w(px(FILTER_MIN))
            .child(field.bare());
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(choose)
            .child(field)
            .child(segments)
            .into_any_element()
    }

    /// The buttons at the right end. A log that has ended cannot be paused.
    fn log_tools(&self, id: u64, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(log) = self.following.logs.read(cx).get(id) else {
            return Vec::new();
        };
        let (paused, empty) = (log.view.is_paused(), log.view.is_empty());
        let following = log.state == LogState::Following;
        let label = if paused {
            strings::RESUME_LOG
        } else {
            strings::PAUSE_LOG
        };
        let pause = (following || paused).then(|| {
            tool("log-pause", label.get()).on_click(cx.listener(move |this, _, _, cx| {
                let logs = &this.following.logs;
                logs.update(cx, |logs, cx| logs.toggle_pause(id, cx));
            }))
        });
        let copy = tool("log-copy", strings::COPY_OUTPUT.get())
            .enabled(!empty)
            .on_click(cx.listener(move |this, _, _, cx| this.copy_log(id, cx)));
        let end = tool("log-end", strings::END_LOG.get())
            .on_click(cx.listener(move |this, _, window, cx| this.end_log(id, window, cx)));
        let tools = pause.into_iter().chain([copy, end]);
        tools.map(ActionButton::into_any_element).collect()
    }

    /// Below the lines of a log that has ended: why, and the way to follow the file again.
    fn log_foot(&self, id: u64, cx: &mut Context<Self>) -> Option<AnyElement> {
        let log = self.following.logs.read(cx).get(id)?;
        let why = match &log.state {
            LogState::Following => return None,
            _ if log.view.last_note() == Some(&TailNote::Denied) => return None,
            LogState::Ended(Finish::NoCommands) | LogState::AwaitsRoot => return None,
            LogState::Ended(Finish::Lost) => Some(strings::LOG_CONNECTION_LOST),
            LogState::Ended(_) => Some(strings::LOG_ENDED),
            LogState::Refused(_) => None,
        };
        let warn = theme::current(cx).colors.status_changed;
        let live = self.log_connection(cx).is_some();
        let again = tool("log-again", strings::FOLLOW_AGAIN.get())
            .enabled(live)
            .on_click(cx.listener(move |this, _, _, cx| this.follow_again(id, cx)));
        let foot = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .py(px(5.))
            .text_size(px(12.))
            .text_color(warn)
            .children(why)
            .child(again);
        Some(foot.into_any_element())
    }
}

/// A log in the button and the menu that choose it.
pub(super) fn log_label(log: &Log) -> String {
    let folder = log.path.parent();
    let folder = folder.as_ref().map_or("/", |folder| folder.as_str());
    strings::log_label(log.path.name(), folder)
}

/// How the state of a log is colored.
enum Mood {
    Plain,
    Care,
    Bad,
}

/// Whether `sudo` could read what the account may not.
fn offers_root(log: &Log) -> bool {
    let denied = log.view.last_note() == Some(&TailNote::Denied);
    log.state == LogState::AwaitsRoot || (denied && !log.root)
}

fn state_of(log: &Log) -> (SharedString, Mood) {
    if log.view.is_paused() {
        let paused = strings::log_paused(log.view.waiting());
        return (paused.into(), Mood::Care);
    }
    let text = match (&log.state, log.view.last_note()) {
        (LogState::Refused(_) | LogState::Ended(Finish::NoCommands), _) => strings::NOT_RUN,
        (LogState::AwaitsRoot, _) | (_, Some(TailNote::Denied)) => strings::LOG_NOT_READABLE,
        (LogState::Ended(_), _) => strings::LOG_INTERRUPTED,
        (LogState::Following, Some(TailNote::Missing | TailNote::Gone)) => strings::LOG_NOT_FOUND,
        (LogState::Following, _) if log.root => {
            return (strings::LOG_RUNNING_AS_ROOT.into(), Mood::Plain);
        }
        (LogState::Following, _) => return (strings::LOG_RUNNING.into(), Mood::Plain),
    };
    (text.into(), Mood::Bad)
}

/// What stands where the lines would be.
fn instead(log: &Log) -> SharedString {
    match (&log.state, log.view.last_note()) {
        (LogState::Refused(why), _) => why.clone(),
        (LogState::Ended(Finish::NoCommands), _) => strings::NO_COMMANDS.into(),
        (LogState::AwaitsRoot, _) | (_, Some(TailNote::Denied)) => {
            strings::log_denied(log.path.name()).into()
        }
        _ if log.view.has_lines() => strings::NOTHING_FITS.into(),
        (_, Some(TailNote::Missing | TailNote::Gone)) => {
            strings::log_missing(log.path.as_str()).into()
        }
        (LogState::Following, _) => strings::AWAITING_LINES.into(),
        (LogState::Ended(_), _) => SharedString::default(),
    }
}

fn row(log: &Log, index: usize) -> Option<OutputRow> {
    let LogRow { text, level, note } = log.view.row(index)?;
    let Some(note) = note else {
        let words = &log.view.filter().words;
        return Some(OutputRow::Log {
            text: text.to_owned().into(),
            level,
            marked: marked(words, text),
        });
    };
    Some(OutputRow::Note(said(note, text)))
}

/// A note of `tail` in the words of Sluice; an unknown one stays as it came.
fn said(note: &TailNote, text: &str) -> SharedString {
    let known = match note {
        TailNote::Missing => strings::FILE_MISSING,
        TailNote::Denied => strings::FILE_DENIED,
        TailNote::Replaced => strings::FILE_REPLACED,
        TailNote::Appeared => strings::FILE_APPEARED,
        TailNote::Gone => strings::FILE_GONE,
        TailNote::Truncated => strings::FILE_TRUNCATED,
        TailNote::Again => strings::FOLLOWING_AGAIN,
        TailNote::Other(_) => return text.to_owned().into(),
    };
    known.into()
}

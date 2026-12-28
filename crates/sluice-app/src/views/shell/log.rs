//! The log tab of the lower area: which file of the server in front is on screen and what
//! can be done with it.

mod panel;

use std::{collections::HashMap, sync::Arc};

use gpui_kit::{
    App, AppContext as _, ClickEvent, ClipboardItem, Context, Entity, ListState, Window, px,
};
use sluice_core::{LevelFilter, LogFilter, RemotePath, ServerId};
use sluice_remote::RemoteFs;

use super::{Shell, dock::Lower};
use crate::{
    components::{FieldEvent, FieldState, MenuLine, OpenMenu, field_state, output_state},
    model::{Log, Logs, Phase},
    strings,
};

/// What the window keeps for followed files.
pub(super) struct Following {
    pub(super) logs: Entity<Logs>,
    /// The log the user picked of each server; without one it is the newest.
    chosen: HashMap<ServerId, u64>,
    /// Holds the words of the log on screen.
    field: Entity<FieldState>,
    list: ListState,
    drawn: Option<Drawn>,
}

/// What the list was last told about.
#[derive(Clone, Copy)]
struct Drawn {
    log: u64,
    /// The choice of lines and how many rows had left its front, see `LogView::place`.
    place: (u64, usize),
    rows: usize,
}

impl Following {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let logs = cx.new(|_| Logs::default());
        cx.observe(&logs, |_, _, cx| cx.notify()).detach();
        let field = field_state(strings::LOG_FILTER_HINT, false, window, cx);
        cx.subscribe(&field, |this, _, event: &FieldEvent, cx| {
            if matches!(event, FieldEvent::Change) {
                this.filter_log(cx);
            }
        })
        .detach();
        Self {
            logs,
            chosen: HashMap::new(),
            field,
            list: output_state(0),
            drawn: None,
        }
    }

    fn of<'a>(&self, logs: &'a Logs, server: &'a ServerId) -> Option<&'a Log> {
        let chosen = self.chosen.get(server).and_then(|&id| logs.get(id));
        chosen.or_else(|| logs.of(server).last())
    }
}

impl Shell {
    /// Whether the front tab's server has a log to show.
    pub(super) fn offers_log(&self, cx: &App) -> bool {
        self.shown_log(cx).is_some()
    }

    /// The log the tab has on screen.
    fn shown_log<'a>(&self, cx: &'a App) -> Option<&'a Log> {
        let server = self.tabs.front().session.read(cx).chosen()?;
        self.following.of(self.following.logs.read(cx), server)
    }

    /// Before drawing: the list learns what has come, and the field gets the words of the
    /// log it now stands for.
    pub(super) fn sync_log(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(log) = self.shown_log(cx) else {
            return;
        };
        let drawn = Drawn {
            log: log.id,
            place: log.view.place(),
            rows: log.view.len(),
        };
        let words = log.view.filter().words.clone();
        let last = self.following.drawn.replace(drawn);
        match last.filter(|last| last.log == drawn.log && last.place.0 == drawn.place.0) {
            Some(last) => {
                let gone = (drawn.place.1 - last.place.1).min(last.rows);
                let known = last.rows - gone;
                self.following.list.splice(0..gone, 0);
                self.following.list.splice(known..known, drawn.rows - known);
            }
            None => self.following.list = output_state(drawn.rows),
        }
        if last.is_none_or(|last| last.log != drawn.log) {
            let field = &self.following.field;
            field.update(cx, |field, cx| field.set_value(words, window, cx));
        }
    }

    /// Follows a file of the server in front and shows its log.
    pub(super) fn follow_log(&mut self, path: RemotePath, cx: &mut Context<Self>) {
        let Some((server, files)) = self.log_connection(cx) else {
            return;
        };
        let logs = &self.following.logs;
        let owner = server.clone();
        if let Some(id) = logs.update(cx, |logs, cx| logs.open(owner, path, files, cx)) {
            self.following.chosen.insert(server, id);
            self.open_lower(Lower::Log, cx);
        } else {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| {
                files.say(strings::TOO_MANY_LOGS.to_owned(), None, cx);
            });
        }
    }

    /// The server of the front tab and its connection, while there is one.
    fn log_connection(&self, cx: &App) -> Option<(ServerId, Arc<dyn RemoteFs>)> {
        let session = self.tabs.front().session.read(cx);
        let Phase::Connected(files) = session.phase() else {
            return None;
        };
        Some((session.chosen()?.clone(), Arc::clone(files)))
    }

    fn follow_as_root(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some((_, files)) = self.log_connection(cx) {
            let logs = &self.following.logs;
            logs.update(cx, |logs, cx| logs.follow_as_root(id, files, cx));
        }
    }

    fn follow_again(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some((_, files)) = self.log_connection(cx) {
            let logs = &self.following.logs;
            logs.update(cx, |logs, cx| logs.follow_again(id, files, cx));
        }
    }

    /// Ends a log; with the last one of the server the lower area closes.
    fn end_log(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let logs = &self.following.logs;
        logs.update(cx, |logs, cx| logs.close(id, cx));
        if !self.offers_log(cx) {
            self.close_lower(window, cx);
        }
    }

    fn set_levels(&mut self, levels: LevelFilter, cx: &mut Context<Self>) {
        self.change_filter(|filter| filter.levels = levels, cx);
    }

    fn filter_log(&mut self, cx: &mut Context<Self>) {
        let words = self.following.field.read(cx).value().to_string();
        self.change_filter(|filter| filter.words = words, cx);
    }

    fn change_filter(&mut self, change: impl FnOnce(&mut LogFilter), cx: &mut Context<Self>) {
        let Some(log) = self.shown_log(cx) else {
            return;
        };
        let (id, mut filter) = (log.id, log.view.filter().clone());
        change(&mut filter);
        let logs = &self.following.logs;
        logs.update(cx, |logs, cx| logs.set_filter(id, filter, cx));
    }

    fn copy_log(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(log) = self.following.logs.read(cx).get(id) {
            let text = log.view.text();
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    /// The menu of the open logs of the server.
    fn choose_log(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.shown_log(cx) else {
            return;
        };
        let (shown, server) = (shown.id, shown.server.clone());
        let logs = self.following.logs.read(cx);
        let entries: Vec<_> = logs
            .of(&server)
            .map(|log| (log.id, panel::log_label(log)))
            .collect();
        let lines = entries
            .into_iter()
            .map(|(id, label)| {
                let server = server.clone();
                let pick = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                    this.following.chosen.insert(server.clone(), id);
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

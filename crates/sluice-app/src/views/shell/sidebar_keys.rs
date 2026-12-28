//! The list of the servers is one stop of the keyboard: the arrows go through it, Enter
//! connects and the menu key opens the menu of a server.

use gpui_kit::{Context, KeyDownEvent, Window, point, px};
use sluice_core::ServerId;

use super::Shell;
use crate::views::grouped::{ServerLine, server_lines};

impl Shell {
    /// The servers the list shows, each with its place among the lines.
    fn listed_servers(&self, cx: &mut Context<Self>) -> Vec<(usize, ServerId)> {
        let narrow = self.catalog.read(cx).settings().layout.sidebar_narrow;
        let stays = |server: &sluice_core::ServerProfile| self.connected(&server.id, cx);
        let lines = server_lines(&self.catalog, "nav-group", !narrow, stays, cx);
        lines
            .into_iter()
            .enumerate()
            .filter_map(|(line, entry)| match entry {
                ServerLine::Server(_, server, _) => Some((line, server.id)),
                ServerLine::Group(_) | ServerLine::Divider => None,
            })
            .collect()
    }

    /// The server the keys are on: the one they moved to, or else the one of the front tab.
    pub(super) fn sidebar_cursor(&self, cx: &gpui_kit::App) -> Option<ServerId> {
        let chosen = || self.tabs.front().session.read(cx).chosen().cloned();
        let first = || Some(self.catalog.read(cx).servers().first()?.id.clone());
        let moved = self.sidebar.cursor.clone();
        moved
            .filter(|id| self.catalog.read(cx).server(id).is_some())
            .or_else(chosen)
            .or_else(first)
    }

    pub(super) fn sidebar_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The buttons and headings have keys of their own.
        if !self.sidebar.focus.is_focused(window) {
            return;
        }
        let servers = self.listed_servers(cx);
        let at = self.sidebar_cursor(cx);
        let at = servers.iter().position(|(_, id)| Some(id) == at.as_ref());
        let last = servers.len().saturating_sub(1);
        let stroke = &event.keystroke;
        let next = match stroke.key.as_str() {
            "down" => at.map_or(0, |at| (at + 1).min(last)),
            "up" => at.map_or(last, |at| at.saturating_sub(1)),
            "home" => 0,
            "end" => last,
            key => {
                let Some((line, id)) = at.and_then(|at| servers.get(at).cloned()) else {
                    return;
                };
                if key == "enter" {
                    self.connect_from_list(id, window, cx);
                } else if key == "menu" || (key == "f10" && stroke.modifiers.shift) {
                    self.server_menu_at(line, &id, window, cx);
                } else {
                    return;
                }
                cx.stop_propagation();
                return;
            }
        };
        if let Some((line, id)) = servers.get(next) {
            self.sidebar.scroll.scroll_to_item(*line);
            self.sidebar.cursor = Some(id.clone());
            cx.notify();
        }
        cx.stop_propagation();
    }

    /// Opens a server and takes the keyboard to its files; a question about it comes first.
    fn connect_from_list(&mut self, id: ServerId, window: &mut Window, cx: &mut Context<Self>) {
        let files = self.tabs.front().files.clone();
        files.update(cx, |files, cx| files.take_keyboard(window, cx));
        self.connect(id, false, window, cx);
    }

    fn server_menu_at(
        &mut self,
        line: usize,
        id: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(entry) = self.sidebar.scroll.bounds_for_item(line) {
            let position = point(entry.left() + px(24.), entry.bottom());
            self.open_server_menu(id, position, window, cx);
        }
    }
}

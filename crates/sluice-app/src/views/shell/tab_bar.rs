//! What the strip in the title line shows, and the menus of the right mouse button on a tab
//! and on a server.

use gpui_kit::{AnyElement, App, Context, IntoElement as _, Pixels, Point, SharedString, Window};
use sluice_core::ServerId;

use super::Shell;
use crate::{
    components::{
        IconButton, MenuItem, MenuLine, OpenMenu, TabActions, TabItem, TabSign, tab_strip,
    },
    model::{Phase, Session},
    strings,
    views::keys::Action,
};

impl Shell {
    /// The server of a tab, or that it has none.
    pub(super) fn tab_name(&self, index: usize, cx: &App) -> String {
        let server = self.tabs.list[index].session.read(cx).server(cx);
        server.map_or_else(|| strings::NEW_TAB.to_owned(), |server| server.name.clone())
    }

    fn tab_item(&self, index: usize, cx: &App) -> TabItem {
        let tab = &self.tabs.list[index];
        let session = tab.session.read(cx);
        let server = session.server(cx);
        let running = server.map_or(0, |server| self.transfers.read(cx).active_for(&server.id));
        let live = matches!(session.phase(), Phase::Connected(_));
        let asking = session.awaits_user() || tab.files.read(cx).has_question();
        let sign = match server {
            _ if asking => TabSign::Question,
            None => TabSign::Empty,
            Some(_) if running > 0 => TabSign::Busy,
            Some(_) if live => TabSign::Live,
            Some(_) => TabSign::Offline,
        };
        let state = server.map_or_else(
            || strings::NO_SERVER_CHOSEN.to_owned(),
            |server| {
                let account = format!("{}@{}", server.user, server.host);
                let folders = tab.files.read(cx).folders(cx);
                let folder = folders.as_ref().map_or("", |(_, remote)| remote.as_str());
                strings::tab_state(&account, live.then_some(folder), running)
            },
        );
        let earlier = self.tabs.list.iter().take(index);
        let same = earlier
            .filter(|other| other.session.read(cx).chosen() == session.chosen())
            .count();
        TabItem {
            label: self.tab_name(index, cx).into(),
            number: (server.is_some() && same > 0).then_some(same + 1),
            sign,
            state: state.into(),
            current: index == self.tabs.front,
        }
    }

    /// The tabs and the button that adds one.
    pub(super) fn tab_bar(&self, cx: &mut Context<Self>) -> (AnyElement, AnyElement) {
        let tabs = (0..self.tabs.list.len())
            .map(|index| self.tab_item(index, cx))
            .collect();
        let (show, close, menu) = (cx.entity(), cx.entity(), cx.entity());
        let actions = TabActions {
            show: Box::new(move |index, window, cx| {
                show.update(cx, |this, cx| this.show_tab(index, window, cx));
            }),
            close: Box::new(move |index, window, cx| {
                close.update(cx, |this, cx| this.close_tab(index, window, cx));
            }),
            menu: Box::new(move |index, position, window, cx| {
                menu.update(cx, |this, cx| {
                    this.open_tab_menu(index, position, window, cx);
                });
            }),
            close_label: strings::CLOSE_TAB.into(),
        };
        let add = IconButton::new(
            "new-tab",
            "plus",
            SharedString::from(format!(
                "{} ({})",
                strings::NEW_TAB,
                Action::NewTab.keys().label()
            )),
            cx.listener(|this, _, window, cx| this.add_tab(None, window, cx)),
        );
        let strip = tab_strip(tabs, &self.tabs.scroll, actions, cx);
        (strip, add.into_any_element())
    }

    fn open_tab_menu(
        &mut self,
        index: usize,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.list.get(index) else {
            return;
        };
        let (id, session) = (tab.id, tab.session.read(cx));
        let has_server = session.chosen().is_some();
        let idle = matches!(session.phase(), Phase::Idle);
        let duplicate = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            if let Some(index) = this.tabs.position(id) {
                this.duplicate(index, window, cx);
            }
        };
        let disconnect = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            if let Some(index) = this.tabs.position(id) {
                this.show_tab(index, window, cx);
                let session = &this.tabs.front().session;
                session.update(cx, Session::disconnect);
            }
        };
        let close = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            if let Some(index) = this.tabs.position(id) {
                this.close_tab(index, window, cx);
            }
        };
        let lines = vec![
            MenuLine::Item(Self::item(strings::DUPLICATE_TAB, duplicate, cx).enabled(has_server)),
            MenuLine::Item(Self::item(strings::DISCONNECT, disconnect, cx).enabled(!idle)),
            MenuLine::Separator,
            MenuLine::Item(
                Self::item(strings::CLOSE_TAB, close, cx)
                    .shortcut(Some(Action::CloseTab.keys().label())),
            ),
        ];
        self.open_context(lines, position, window, cx);
    }

    pub(super) fn open_server_menu(
        &mut self,
        id: &ServerId,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let connect = |own_tab: bool| {
            let id = id.clone();
            move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                this.connect(id.clone(), own_tab, window, cx);
            }
        };
        let edited = id.clone();
        let edit = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.manage(Some(&edited), window, cx);
        };
        let lines: Vec<MenuItem> = vec![
            Self::item(strings::CONNECT, connect(false), cx),
            Self::item(strings::CONNECT_NEW_TAB, connect(true), cx),
            Self::item(strings::EDIT_SERVER, edit, cx),
        ];
        let mut lines: Vec<_> = lines.into_iter().map(MenuLine::Item).collect();
        lines.insert(2, MenuLine::Separator);
        self.open_context(lines, position, window, cx);
    }

    fn open_context(
        &mut self,
        lines: Vec<MenuLine>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.context = None;
            cx.notify();
        };
        self.context = Some(OpenMenu::new(lines, Some(position), close, window, cx));
        cx.notify();
    }
}

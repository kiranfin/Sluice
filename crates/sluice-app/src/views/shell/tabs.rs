//! The tabs: each holds its own connection, folders and questions. The catalog and the
//! queue of transfers are shared.

use gpui_kit::{AppContext as _, Context, Entity, ScrollHandle, Subscription, Window};
use sluice_core::ServerId;

use super::{Shell, terminal_window::Detached};
use crate::views::diff::Opener;
use crate::{
    model::{SavedTabs, Session, Terminal, front_after_close},
    views::{
        files::{Files, FilesEvent},
        prompt::{Cancelled, Prompt},
        questions::LoginQuestion,
        terminal::{TerminalEvent, TerminalView},
        trust::KeyQuestion,
    },
};

/// One connection and everything that shows it.
pub(super) struct Tab {
    /// Stays the same while other tabs come and go.
    pub(super) id: u64,
    pub(super) session: Entity<Session>,
    pub(super) files: Entity<Files>,
    pub(super) prompt: Entity<Prompt>,
    pub(super) keys: Entity<KeyQuestion>,
    pub(super) questions: Entity<LoginQuestion>,
    pub(super) terminal: Entity<TerminalView>,
    /// Where that terminal is drawn.
    pub(super) detached: Detached,
    /// What the window listens to, for as long as the tab is open.
    _subscriptions: Vec<Subscription>,
}

/// The open tabs from left to right. There is always one, except while the window is built.
#[derive(Default)]
pub(super) struct Tabs {
    pub(super) list: Vec<Tab>,
    pub(super) front: usize,
    /// Keeps the strip where it is scrolled to.
    pub(super) scroll: ScrollHandle,
    next_id: u64,
}

impl Tabs {
    /// The tab on screen.
    pub(super) fn front(&self) -> &Tab {
        &self.list[self.front]
    }

    pub(super) fn position(&self, id: u64) -> Option<usize> {
        self.list.iter().position(|tab| tab.id == id)
    }
}

impl Shell {
    /// A tab for `server`, not yet connected and not yet in the list.
    pub(super) fn new_tab(
        &mut self,
        server: Option<ServerId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Tab {
        self.tabs.next_id += 1;
        let id = self.tabs.next_id;
        let session = cx.new(|_| Session::new(self.services.clone(), self.catalog.clone()));
        if let Some(server) = server {
            session.update(cx, |session, cx| session.choose(server, cx));
        }
        let files = cx.new(|cx| {
            let (services, catalog) = (self.services.clone(), self.catalog.clone());
            let shared = (
                self.transfers.clone(),
                self.edits.clone(),
                self.archives.clone(),
            );
            Files::new(services, catalog, session.clone(), shared, window, cx)
        });
        let prompt = cx.new(|cx| Prompt::new(session.clone(), window, cx));
        let keys = cx.new(|cx| KeyQuestion::new(session.clone(), cx));
        let questions = cx.new(|cx| LoginQuestion::new(session.clone(), window, cx));
        let catalog = self.catalog.clone();
        let terminal = cx.new(|cx| TerminalView::new(session.clone(), catalog, cx));
        let tab = Tab {
            id,
            session,
            files,
            prompt,
            keys,
            questions,
            terminal,
            detached: Detached::No,
            _subscriptions: Vec::new(),
        };
        let listening = Self::listen(&tab, window, cx);
        Tab {
            _subscriptions: listening,
            ..tab
        }
    }

    /// What the window listens to in `tab`.
    fn listen(tab: &Tab, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let id = tab.id;
        vec![
            cx.observe_in(&tab.session, window, move |this, session, window, cx| {
                this.attach_edits(&session, cx);
                this.hand_over_login(&session, cx);
                this.remember_tabs(cx);
                this.watch_folders(cx);
                this.leave_terminal(id, window, cx);
                cx.notify();
            }),
            // Its question is drawn here.
            cx.observe(&tab.terminal, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &tab.terminal,
                window,
                move |this, _, event, window, cx| match event {
                    TerminalEvent::Detach => this.detach_terminal(window, cx),
                    TerminalEvent::Dock => this.dock_terminal(id, window, cx),
                },
            ),
            // The dialogs of the file view are drawn here, above everything.
            cx.observe(&tab.files, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &tab.files,
                window,
                |this, _, event, window, cx| match event {
                    FilesEvent::NewServer => this.manage(None, window, cx),
                    FilesEvent::Connect(server) => this.connect(server.clone(), false, window, cx),
                    FilesEvent::Manage(server) => this.manage(Some(server), window, cx),
                    FilesEvent::ManageFolders(server) => this.manage_folders(server, window, cx),
                    FilesEvent::Differences {
                        versions,
                        from_comparison,
                    } => {
                        let opener = if *from_comparison {
                            Opener::Comparison
                        } else {
                            Opener::Files
                        };
                        this.show_differences(versions, opener, cx);
                    }
                    FilesEvent::Versions(subject) => this.show_versions(subject, cx),
                    FilesEvent::TerminalHere(folder) => {
                        this.terminal_here(folder.clone(), window, cx);
                    }
                    FilesEvent::FollowLog(path) => this.follow_log(path.clone(), cx),
                },
            ),
            cx.subscribe(&tab.prompt, move |this, _, _: &Cancelled, cx| {
                this.disconnect_tab(id, cx);
            }),
            cx.subscribe(&tab.keys, move |this, _, _: &Cancelled, cx| {
                this.disconnect_tab(id, cx);
            }),
            cx.subscribe(&tab.questions, move |this, _, _: &Cancelled, cx| {
                this.disconnect_tab(id, cx);
            }),
        ]
    }

    /// Opens the tabs of the last time, without connecting any of them.
    pub(super) fn restore_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let catalog = self.catalog.read(cx);
        let saved = catalog.tabs().restore(|id| catalog.server(id).is_some());
        for server in saved.servers {
            let tab = self.new_tab(server, window, cx);
            self.tabs.list.push(tab);
        }
        self.tabs.front = saved.front;
        for (index, tab) in self.tabs.list.iter().enumerate() {
            if index != saved.front {
                tab.files.update(cx, |files, cx| files.set_front(false, cx));
            }
        }
        self.bring_front(window, cx);
    }

    /// Opens a tab behind the front one and shows it.
    pub(super) fn add_tab(
        &mut self,
        server: Option<ServerId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = self.new_tab(server, window, cx);
        self.send_back(cx);
        self.tabs.front += 1;
        self.tabs.list.insert(self.tabs.front, tab);
        self.bring_front(window, cx);
    }

    pub(super) fn show_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.list.len() {
            return;
        }
        if index != self.tabs.front {
            // Whoever goes through the tabs from a terminal stays in one.
            let typing = self.terminal_has_keyboard(window, cx);
            self.send_back(cx);
            self.tabs.front = index;
            self.bring_front(window, cx);
            if typing {
                self.focus_terminal(window, cx);
            }
        }
    }

    /// Puts the tab at `from` where the one at `to` is. The one on screen stays on screen.
    pub(super) fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let count = self.tabs.list.len();
        if from == to || from >= count || to >= count {
            return;
        }
        let front = self.tabs.front().id;
        let tab = self.tabs.list.remove(from);
        self.tabs.list.insert(to, tab);
        self.tabs.front = self.tabs.position(front).unwrap_or(to);
        self.tabs.scroll.scroll_to_item(self.tabs.front);
        self.remember_tabs(cx);
        cx.notify();
    }

    /// Closes a tab without asking. The last one makes way for an empty one.
    pub(super) fn drop_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let was_front = index == self.tabs.front;
        self.tabs.list.remove(index).detached.close(cx);
        self.watch_folders(cx);
        if self.tabs.list.is_empty() {
            let tab = self.new_tab(None, window, cx);
            self.tabs.list.push(tab);
        }
        self.tabs.front = front_after_close(self.tabs.front, index, self.tabs.list.len());
        if was_front {
            self.bring_front(window, cx);
        } else {
            self.remember_tabs(cx);
            cx.notify();
        }
    }

    /// Takes the keyboard out of a terminal that goes away with its connection.
    fn leave_terminal(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.list.is_empty() || self.tabs.front().id != id {
            return;
        }
        let tab = self.tabs.front();
        let held = tab.terminal.read(cx).holds_keyboard(window);
        if held && !Terminal::available(&tab.session, cx) {
            let files = tab.files.clone();
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
    }

    fn send_back(&self, cx: &mut Context<Self>) {
        let files = &self.tabs.front().files;
        files.update(cx, |files, cx| files.set_front(false, cx));
    }

    fn bring_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.context = None;
        let tab = self.tabs.front();
        tab.files.update(cx, |files, cx| {
            files.set_front(true, cx);
            files.take_keyboard(window, cx);
        });
        tab.prompt.update(cx, Prompt::bring_forward);
        tab.keys.update(cx, KeyQuestion::bring_forward);
        tab.questions.update(cx, LoginQuestion::bring_forward);
        self.tabs.scroll.scroll_to_item(self.tabs.front);
        self.remember_tabs(cx);
        self.watch_folders(cx);
        cx.notify();
    }

    /// Writes down which servers are in the tabs, if that has changed.
    pub(super) fn remember_tabs(&self, cx: &mut Context<Self>) {
        let servers = self.tabs.list.iter();
        let servers = servers
            .map(|tab| tab.session.read(cx).chosen().cloned())
            .collect();
        let tabs = SavedTabs {
            servers,
            front: self.tabs.front,
        };
        self.catalog
            .update(cx, |catalog, cx| catalog.save_tabs(tabs, cx));
    }

    /// Closes the tabs of servers that have been removed.
    pub(super) fn forget_removed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        loop {
            let gone = self.tabs.list.iter().enumerate().find_map(|(index, tab)| {
                let session = tab.session.read(cx);
                let server = session.chosen().filter(|_| session.server(cx).is_none())?;
                Some((index, server.clone()))
            });
            let Some((index, server)) = gone else {
                break;
            };
            self.edits
                .update(cx, |edits, cx| edits.end_for(&server, cx));
            self.following
                .logs
                .update(cx, |logs, cx| logs.close_for(&server, cx));
            self.drop_tab(index, window, cx);
        }
        cx.notify();
    }
}

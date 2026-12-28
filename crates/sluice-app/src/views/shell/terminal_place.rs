//! Where the terminal is: below the files in turn with the transfers, or at one side over
//! the whole height. What shows, opens and closes it depends on that place.

use gpui_kit::{AnyElement, App, Context, IntoElement as _, Window};
use sluice_core::{Layout, Panes, Protocol, RemotePath, TerminalPlace};

use super::{Shell, dock::Lower};
use crate::{
    components::{DockTab, IconButton, Limits, Split, dock},
    model::{Terminal, Went},
    strings,
    views::keys::{self, Action},
};

/// How narrow a terminal at the side can be dragged.
const SIDE_MIN: f32 = 280.;
/// What one file list keeps beside it.
const LIST_MIN: f32 = 260.;

/// The terminal's place as the window shows it.
pub(super) struct TerminalDock {
    /// As last taken over from the settings, so that a change is noticed.
    place: TerminalPlace,
    /// Whether the panel at the side is open. Below, the dock says so.
    open: bool,
}

impl TerminalDock {
    pub(super) fn new(place: TerminalPlace) -> Self {
        Self { place, open: false }
    }
}

/// The places with the button that leads there.
const PLACES: [(TerminalPlace, &str, &str, strings::Text); 3] = [
    (
        TerminalPlace::Left,
        "terminal-to-left",
        "dock-left",
        strings::TERMINAL_LEFT,
    ),
    (
        TerminalPlace::Bottom,
        "terminal-to-bottom",
        "dock-bottom",
        strings::TERMINAL_BELOW,
    ),
    (
        TerminalPlace::Right,
        "terminal-to-right",
        "dock-right",
        strings::TERMINAL_RIGHT,
    ),
];

impl Shell {
    pub(super) fn terminal_place(&self) -> TerminalPlace {
        self.terminal_dock.place
    }

    /// Whether the front tab can have a terminal.
    pub(super) fn can_terminal(&self, cx: &App) -> bool {
        Terminal::available(&self.tabs.front().session, cx)
    }

    /// Whether the terminal is mentioned at all. FTP and FTPS have no shell.
    pub(super) fn offers_terminal(&self, cx: &App) -> bool {
        let session = self.tabs.front().session.read(cx);
        session
            .server(cx)
            .is_none_or(|server| server.protocol == Protocol::Sftp)
    }

    /// Whether the terminal of the front tab is on screen.
    pub(super) fn terminal_shown(&self, cx: &App) -> bool {
        let open = match self.terminal_place() {
            TerminalPlace::Bottom => {
                self.lower == Lower::Terminal && self.transfers.read(cx).is_open()
            }
            TerminalPlace::Left | TerminalPlace::Right => self.terminal_dock.open,
        };
        open && !self.front_detached() && self.can_terminal(cx)
    }

    pub(super) fn terminal_has_keyboard(&self, window: &Window, cx: &App) -> bool {
        self.terminal_shown(cx) && self.tabs.front().terminal.read(cx).has_keyboard(window)
    }

    /// Puts the keyboard into the terminal, if it is on screen.
    pub(super) fn focus_terminal(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_shown(cx) {
            let terminal = self.tabs.front().terminal.clone();
            terminal.update(cx, |terminal, cx| terminal.take_keyboard(window, cx));
        }
    }

    pub(super) fn open_terminal(&mut self, cx: &mut Context<Self>) {
        match self.terminal_place() {
            TerminalPlace::Bottom => self.open_lower(Lower::Terminal, cx),
            TerminalPlace::Left | TerminalPlace::Right => self.terminal_dock.open = true,
        }
        cx.notify();
    }

    /// The terminal goes to a folder of the server and comes on screen, also one that has a
    /// window of its own.
    pub(super) fn terminal_here(
        &mut self,
        folder: RemotePath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_terminal(cx) {
            return;
        }
        let tab = self.tabs.front();
        let (terminal, files) = (tab.terminal.clone(), tab.files.clone());
        let said = match terminal.update(cx, |terminal, cx| terminal.go_to(folder, cx)) {
            Went::Starts => None,
            Went::Typed => Some(strings::CD_TYPED),
            Went::Unwritable => Some(strings::CD_UNWRITABLE),
        };
        if let Some(said) = said {
            files.update(cx, |files, cx| files.say(said, None, cx));
        }
        if self.front_detached() {
            self.raise_terminal(cx);
        } else {
            self.open_terminal(cx);
            self.focus_terminal(window, cx);
        }
    }

    fn close_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_place() == TerminalPlace::Bottom {
            return self.close_lower(window, cx);
        }
        let typing = self.terminal_has_keyboard(window, cx);
        self.terminal_dock.open = false;
        if typing {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
        cx.notify();
    }

    pub(super) fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.front_detached() {
            self.raise_terminal(cx);
        } else if self.terminal_shown(cx) {
            self.close_terminal(window, cx);
        } else if self.can_terminal(cx) {
            self.open_terminal(cx);
            self.focus_terminal(window, cx);
        }
    }

    /// The key of the terminal: goes there, or closes it if the keyboard is there already.
    pub(super) fn go_to_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_shown(cx) && !self.terminal_has_keyboard(window, cx) {
            self.focus_terminal(window, cx);
        } else {
            self.toggle_terminal(window, cx);
        }
    }

    /// Takes over a changed place. A terminal on screen stays on screen, with its shell
    /// and, if it had it, the keyboard.
    pub(super) fn follow_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = self.catalog.read(cx).settings().layout.terminal_place;
        if place == self.terminal_place() {
            return;
        }
        let shown = self.terminal_shown(cx);
        let typing = self.terminal_has_keyboard(window, cx);
        self.terminal_dock = TerminalDock::new(place);
        // Below, the transfers are what is left when the terminal is elsewhere.
        self.lower = Lower::Transfers;
        if shown {
            self.open_terminal(cx);
        }
        if typing {
            self.focus_terminal(window, cx);
        }
    }

    /// The button of the terminal's heading: to another place, with the keyboard in it.
    fn move_terminal(&mut self, place: TerminalPlace, window: &mut Window, cx: &mut Context<Self>) {
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(|settings| settings.layout.terminal_place = place, cx);
        });
        self.follow_place(window, cx);
        self.focus_terminal(window, cx);
    }

    /// The buttons in the terminal's heading: the other places and its own window.
    pub(super) fn terminal_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let own = cx.listener(|this, _, window, cx| this.detach_terminal(window, cx));
        let tip = keys::keyed(strings::DETACH, Action::DetachTerminal.written(cx));
        let own = IconButton::new("terminal-detach", "pop-out", tip, own);
        PLACES
            .into_iter()
            .filter(|(place, ..)| *place != self.terminal_place())
            .map(|(place, id, icon, label)| {
                let go = cx.listener(move |this, _, window, cx| {
                    this.move_terminal(place, window, cx);
                });
                IconButton::new(id, icon, label, go).into_any_element()
            })
            .chain([own.into_any_element()])
            .collect()
    }

    fn side_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let heading = DockTab::new(
            "dock-terminal",
            strings::TERMINAL,
            true,
            move |window, cx| {
                view.update(cx, |this, cx| this.focus_terminal(window, cx));
            },
        );
        let mut tools = self.terminal_tools(cx);
        let close = IconButton::new(
            "close-terminal",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, window, cx| this.close_terminal(window, cx)),
        );
        tools.push(close.into_any_element());
        let body = self.tabs.front().terminal.clone().into_any_element();
        dock(vec![heading], Vec::new(), tools, body, cx)
    }

    /// The files and transfers in `page`, with the terminal beside them if it is there.
    pub(super) fn with_side(&self, page: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let place = self.terminal_place();
        if place == TerminalPlace::Bottom || !self.terminal_shown(cx) {
            return page;
        }
        let layout = &self.catalog.read(cx).settings().layout;
        let terminal = Layout::share(layout.terminal_share);
        let page_min = match layout.panes {
            Panes::Both => 2. * LIST_MIN + 8.,
            Panes::ServerOnly => LIST_MIN,
        };
        let left = place == TerminalPlace::Left;
        let panel = self.side_panel(cx);
        let (first, second, share, mins) = if left {
            (panel, page, terminal, (SIDE_MIN, page_min))
        } else {
            (page, panel, 1. - terminal, (page_min, SIDE_MIN))
        };
        let limits = Limits {
            sized: (mins.0, f32::MAX),
            rest: mins.1,
        };
        let (catalog, reset) = (self.catalog.clone(), self.catalog.clone());
        let split = Split::columns("split-terminal", share, limits, first, second);
        let split = split.on_resize(move |share, _, cx| {
            let terminal = Layout::thousandths(if left { share } else { 1. - share });
            catalog.update(cx, |catalog, cx| {
                catalog.drag_settings(
                    move |settings| settings.layout.terminal_share = terminal,
                    cx,
                );
            });
        });
        let split = split.on_reset(move |_, cx| {
            let terminal = Layout::default().terminal_share;
            reset.update(cx, |catalog, cx| {
                catalog.change_settings(move |s| s.layout.terminal_share = terminal, cx);
            });
        });
        split.into_any_element()
    }
}

//! The area below the file lists, with the transfers or the terminal of the front tab.

use gpui_kit::{AnyElement, App, Context, IntoElement as _, Window};

use sluice_core::Protocol;

use super::{Page, Shell, queue};
use crate::{
    components::{DockTab, IconButton, Limits, Split, dock},
    model::{Terminal, Transfers},
    strings,
};

/// What the lower area was last asked to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Lower {
    #[default]
    Transfers,
    Terminal,
}

/// How low and how high the lower area can be dragged.
const HEIGHTS: (f32, f32) = (80., 640.);
/// What the page above it keeps.
const PAGE_MIN: f32 = 200.;

impl Shell {
    /// Whether the front tab can have a terminal.
    pub(super) fn can_terminal(&self, cx: &App) -> bool {
        self.page == Page::Files && Terminal::available(&self.tabs.front().session, cx)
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
        self.lower == Lower::Terminal && self.transfers.read(cx).is_open() && self.can_terminal(cx)
    }

    /// Whether the transfers are on screen.
    pub(super) fn queue_shown(&self, cx: &App) -> bool {
        self.page == Page::Files && self.transfers.read(cx).is_open() && !self.terminal_shown(cx)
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

    fn open_lower(&mut self, what: Lower, cx: &mut Context<Self>) {
        self.lower = what;
        self.transfers
            .update(cx, |transfers, cx| transfers.set_open(true, cx));
        cx.notify();
    }

    pub(super) fn close_lower(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typing = self.terminal_has_keyboard(window, cx);
        // Transfers that open it on their own are what it then shows.
        self.lower = Lower::Transfers;
        self.transfers
            .update(cx, |transfers, cx| transfers.set_open(false, cx));
        if typing {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
        cx.notify();
    }

    pub(super) fn toggle_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.queue_shown(cx) {
            self.close_lower(window, cx);
        } else {
            self.open_lower(Lower::Transfers, cx);
        }
    }

    pub(super) fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_shown(cx) {
            self.close_lower(window, cx);
        } else if self.can_terminal(cx) {
            self.open_lower(Lower::Terminal, cx);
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

    fn lower_tabs(&self, cx: &mut Context<Self>) -> Vec<DockTab> {
        let terminal = self.terminal_shown(cx);
        let view = cx.entity();
        let to_queue = view.clone();
        let label = strings::transfers_tab(self.transfers.read(cx).active());
        let mut tabs = vec![DockTab::new(
            "dock-transfers",
            label,
            !terminal,
            move |_, cx| {
                to_queue.update(cx, |this, cx| this.open_lower(Lower::Transfers, cx));
            },
        )];
        if self.can_terminal(cx) {
            tabs.push(DockTab::new(
                "dock-terminal",
                strings::TERMINAL,
                terminal,
                move |window, cx| {
                    view.update(cx, |this, cx| {
                        this.open_lower(Lower::Terminal, cx);
                        this.focus_terminal(window, cx);
                    });
                },
            ));
        }
        tabs
    }

    fn lower_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.page != Page::Files || !self.transfers.read(cx).is_open() {
            return None;
        }
        let terminal = self.terminal_shown(cx);
        let mut tools = Vec::new();
        if !terminal {
            tools.extend(self.queue_tools(cx));
        }
        let close = IconButton::new(
            "close-queue",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, window, cx| this.close_lower(window, cx)),
        );
        tools.push(close.into_any_element());
        let body = if terminal {
            self.tabs.front().terminal.clone().into_any_element()
        } else {
            queue::table(&self.transfers, cx)
        };
        Some(dock(self.lower_tabs(cx), tools, body, cx))
    }

    /// The page with the lower area below it, divided by a line that can be dragged.
    pub(super) fn with_lower(&self, content: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let Some(lower) = self.lower_panel(cx) else {
            return content;
        };
        let height = f32::from(self.catalog.read(cx).settings().layout.bottom_height);
        let limits = Limits {
            sized: HEIGHTS,
            rest: PAGE_MIN,
        };
        let catalog = self.catalog.clone();
        Split::rows("split-bottom", height, limits, content, lower)
            .on_resize(move |height, _, cx| {
                // Heights of a window are far below the largest number that fits.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let height = height.round() as u16;
                catalog.update(cx, |catalog, cx| {
                    catalog.drag_settings(|s| s.layout.bottom_height = height, cx);
                });
            })
            .into_any_element()
    }

    /// The buttons of the queue, while it has something to do with them.
    fn queue_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let transfers = self.transfers.read(cx);
        let (count, active) = (transfers.items().len(), transfers.active());
        let clear = (count > active).then(|| {
            queue::tool("clear-finished", strings::CLEAR_FINISHED)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.transfers.update(cx, Transfers::clear_finished);
                }))
                .into_any_element()
        });
        let cancel = (active > 1).then(|| {
            queue::tool("cancel-all", strings::CANCEL_ALL)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.transfers.update(cx, Transfers::cancel_all);
                }))
                .into_any_element()
        });
        clear.into_iter().chain(cancel).collect()
    }
}

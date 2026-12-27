//! The area below the file lists, with the transfers, the output of server commands, the
//! followed logs or, if it is its place, the terminal of the front tab.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, div, px,
};

use sluice_core::TerminalPlace;

use super::{Shell, queue};
use crate::{
    components::{DockTab, IconButton, Limits, Split, dock},
    model::Transfers,
    strings, theme,
};

/// What the lower area was last asked to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Lower {
    #[default]
    Transfers,
    Terminal,
    Output,
    Log,
}

/// How low and how high the lower area can be dragged.
const HEIGHTS: (f32, f32) = (80., 640.);
/// What the page above it keeps.
const PAGE_MIN: f32 = 200.;

impl Shell {
    /// Whether the transfers are on screen.
    pub(super) fn queue_shown(&self, cx: &App) -> bool {
        self.transfers.read(cx).is_open() && self.showing(cx) == Lower::Transfers
    }

    /// What the lower area has in it. A tab may lack what was asked for in another one.
    fn showing(&self, cx: &App) -> Lower {
        if self.terminal_below(cx) {
            Lower::Terminal
        } else if self.lower == Lower::Output && self.offers_output(cx) {
            Lower::Output
        } else if self.lower == Lower::Log && self.offers_log(cx) {
            Lower::Log
        } else {
            Lower::Transfers
        }
    }

    /// Whether the lower area shows the terminal.
    pub(super) fn terminal_below(&self, cx: &App) -> bool {
        self.terminal_place() == TerminalPlace::Bottom && self.terminal_shown(cx)
    }

    pub(super) fn open_lower(&mut self, what: Lower, cx: &mut Context<Self>) {
        self.lower = what;
        self.transfers
            .update(cx, |transfers, cx| transfers.set_open(true, cx));
        cx.notify();
    }

    /// Takes the keyboard out of a terminal of the lower area that is about to go away.
    pub(super) fn give_up_terminal(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_below(cx) && self.terminal_has_keyboard(window, cx) {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
    }

    pub(super) fn close_lower(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.give_up_terminal(window, cx);
        // Transfers that open it on their own are what it then shows.
        self.lower = Lower::Transfers;
        self.transfers
            .update(cx, |transfers, cx| transfers.set_open(false, cx));
        cx.notify();
    }

    pub(super) fn toggle_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.queue_shown(cx) {
            self.close_lower(window, cx);
        } else {
            self.open_lower(Lower::Transfers, cx);
        }
    }

    fn lower_tabs(&self, cx: &mut Context<Self>) -> Vec<DockTab> {
        let showing = self.showing(cx);
        let view = cx.entity();
        let to_queue = view.clone();
        let label = strings::transfers_tab(self.transfers.read(cx).active());
        let mut tabs = vec![DockTab::new(
            "dock-transfers",
            label,
            showing == Lower::Transfers,
            move |_, cx| {
                to_queue.update(cx, |this, cx| this.open_lower(Lower::Transfers, cx));
            },
        )];
        if self.terminal_place() == TerminalPlace::Bottom && self.can_terminal(cx) {
            let view = view.clone();
            tabs.push(DockTab::new(
                "dock-terminal",
                strings::TERMINAL,
                showing == Lower::Terminal,
                move |window, cx| {
                    view.update(cx, |this, cx| {
                        if this.front_detached() {
                            return this.raise_terminal(cx);
                        }
                        this.open_lower(Lower::Terminal, cx);
                        this.focus_terminal(window, cx);
                    });
                },
            ));
        }
        if self.offers_output(cx) {
            let view = view.clone();
            tabs.push(DockTab::new(
                "dock-output",
                strings::OUTPUT,
                showing == Lower::Output,
                move |_, cx| {
                    view.update(cx, |this, cx| this.open_lower(Lower::Output, cx));
                },
            ));
        }
        if self.offers_log(cx) {
            tabs.push(DockTab::new(
                "dock-log",
                strings::LOG,
                showing == Lower::Log,
                move |_, cx| {
                    view.update(cx, |this, cx| this.open_lower(Lower::Log, cx));
                },
            ));
        }
        tabs
    }

    fn lower_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.transfers.read(cx).is_open() {
            return None;
        }
        let showing = self.showing(cx);
        let lead = match showing {
            Lower::Output => self.output_lead(cx),
            Lower::Log => self.log_lead(cx),
            Lower::Transfers | Lower::Terminal => Vec::new(),
        };
        let mut tools = match showing {
            Lower::Transfers => self.queue_tools(cx),
            Lower::Terminal => self.terminal_tools(cx),
            Lower::Output => self.output_tools(cx),
            // The log has a line of tools of its own.
            Lower::Log => Vec::new(),
        };
        let close = IconButton::new(
            "close-queue",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, window, cx| this.close_lower(window, cx)),
        );
        tools.push(close.into_any_element());
        let body = match showing {
            Lower::Transfers => queue::table(&self.transfers, cx),
            Lower::Terminal => self.tabs.front().terminal.clone().into_any_element(),
            Lower::Output => self.output_body(cx),
            Lower::Log => self.log_body(cx),
        };
        let accent = theme::current(cx).colors.accent;
        let area = div()
            .size_full()
            .track_focus(&self.lower_focus)
            .rounded(px(10.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .child(dock(self.lower_tabs(cx), lead, tools, body, cx));
        Some(area.into_any_element())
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
        let (catalog, reset) = (self.catalog.clone(), self.catalog.clone());
        Split::rows("split-bottom", height, limits, content, lower)
            .on_resize(move |height, _, cx| {
                // Heights of a window are far below the largest number that fits.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let height = height.round() as u16;
                catalog.update(cx, |catalog, cx| {
                    catalog.drag_settings(move |s| s.layout.bottom_height = height, cx);
                });
            })
            .on_reset(move |_, cx| {
                let height = sluice_core::Layout::default().bottom_height;
                reset.update(cx, |catalog, cx| {
                    catalog.change_settings(move |s| s.layout.bottom_height = height, cx);
                });
            })
            .into_any_element()
    }

    /// The buttons of the queue, while it has something to do with them.
    fn queue_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let transfers = self.transfers.read(cx);
        let (count, active) = (transfers.items().len(), transfers.active());
        let clear = (count > active).then(|| {
            queue::tool("clear-finished", strings::CLEAR_FINISHED.get())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.transfers.update(cx, Transfers::clear_finished);
                }))
                .into_any_element()
        });
        let cancel = (active > 1).then(|| {
            queue::tool("cancel-all", strings::CANCEL_ALL.get())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.transfers.update(cx, Transfers::cancel_all);
                }))
                .into_any_element()
        });
        clear.into_iter().chain(cancel).collect()
    }
}

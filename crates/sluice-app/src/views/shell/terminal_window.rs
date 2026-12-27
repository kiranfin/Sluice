//! The terminal of one tab in a window of its own: a short title line with the server and
//! the way back, then the same view of the same shell. Only the drawing moves.

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, TitlebarOptions, WeakEntity, Window,
    WindowBounds, WindowId, WindowOptions, div, px, size,
};

use super::{Shell, frame::surface};
use crate::{
    components::{ActionButton, ButtonKind, SmoothScroll, window_bar},
    model::Session,
    strings,
    views::terminal::{TerminalEvent, TerminalView},
};

/// Size of a new terminal window, and the smallest that still shows a shell.
const SIZE: (f32, f32) = (820., 520.);
const MINIMUM: (f32, f32) = (420., 240.);

/// Where the terminal of a tab is drawn.
#[derive(Debug, Clone, Copy, Default)]
pub(super) enum Detached {
    /// In the main window.
    #[default]
    No,
    /// Its own window is on the way.
    Opening,
    /// In this window.
    Window(AnyWindowHandle),
}

impl Detached {
    pub(super) fn is_detached(self) -> bool {
        !matches!(self, Self::No)
    }

    fn id(self) -> Option<WindowId> {
        match self {
            Self::Window(handle) => Some(handle.window_id()),
            Self::No | Self::Opening => None,
        }
    }

    /// Closes the window, if there is one.
    pub(super) fn close(self, cx: &mut App) {
        if let Self::Window(handle) = self {
            // A window that is gone already needs no closing.
            handle
                .update(cx, |_, window, _| window.remove_window())
                .ok();
        }
    }
}

/// Root view of a terminal window.
struct TerminalWindow {
    session: Entity<Session>,
    terminal: Entity<TerminalView>,
}

impl TerminalWindow {
    fn new(
        session: Entity<Session>,
        terminal: Entity<TerminalView>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The server of the title line, and the question about a paste.
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&terminal, |_, _, cx| cx.notify()).detach();
        Self { session, terminal }
    }
}

impl Render for TerminalWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let server = self.session.read(cx).server(cx);
        let name = server.map_or_else(|| strings::TERMINAL.into(), |s| s.name.clone());
        let terminal = self.terminal.clone();
        let dock = ActionButton::new("terminal-dock", strings::DOCK, ButtonKind::Secondary)
            .small()
            .on_click(move |_, _, cx| {
                terminal.update(cx, |_, cx| cx.emit(TerminalEvent::Dock));
            });
        let question = self.terminal.update(cx, |t, cx| t.dialog(cx));
        let window_content = surface(cx)
            .relative()
            .child(window_bar(name, dock.into_any_element(), cx))
            .child(div().flex_1().min_h_0().child(self.terminal.clone()))
            .children(question);
        SmoothScroll::new(window_content)
    }
}

impl Shell {
    /// Whether the terminal of the front tab has a window of its own.
    pub(super) fn front_detached(&self) -> bool {
        self.tabs.front().detached.is_detached()
    }

    /// Takes the terminal of the front tab into a window of its own, or back from it.
    pub(super) fn toggle_detached(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.front_detached() {
            self.dock_terminal(self.tabs.front().id, window, cx);
        } else if self.can_terminal(cx) {
            self.detach_terminal(window, cx);
        }
    }

    pub(super) fn detach_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.front_detached() || !self.can_terminal(cx) {
            return;
        }
        let tab = self.tabs.front();
        let (id, session, terminal) = (tab.id, tab.session.clone(), tab.terminal.clone());
        // The keyboard must not stay on what leaves this window.
        if terminal.read(cx).holds_keyboard(window) {
            let files = tab.files.clone();
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
        terminal.update(cx, |terminal, cx| terminal.set_detached(true, cx));
        let title = self.tab_name(self.tabs.front, cx);
        self.tabs.list[self.tabs.front].detached = Detached::Opening;
        let opening = gpui_kit::open_window(options(title, cx), cx, move |window, cx| {
            terminal.update(cx, |terminal, cx| terminal.take_keyboard(window, cx));
            cx.new(|cx| TerminalWindow::new(session, terminal, cx))
        });
        cx.spawn(async move |this, cx| {
            let opened = opening.await;
            // Without the shell there is nothing left to tell.
            this.update(cx, |this, cx| match opened {
                Ok((handle, _)) => this.opened(id, handle, cx),
                Err(error) => {
                    tracing::error!(%error, "the terminal window did not open");
                    this.back_in_place(id, cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn opened(&mut self, tab: u64, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        let waiting = self
            .tabs
            .position(tab)
            .filter(|&index| matches!(self.tabs.list[index].detached, Detached::Opening));
        match waiting {
            Some(index) => self.tabs.list[index].detached = Detached::Window(handle),
            // The tab was closed or docked in the meantime.
            None => Detached::Window(handle).close(cx),
        }
    }

    /// Marks the terminal of a tab as drawn in the main window again. It does not show it.
    fn back_in_place(&mut self, tab: u64, cx: &mut Context<Self>) -> Detached {
        let Some(index) = self.tabs.position(tab) else {
            return Detached::No;
        };
        let tab = &mut self.tabs.list[index];
        let was = std::mem::take(&mut tab.detached);
        tab.terminal
            .update(cx, |terminal, cx| terminal.set_detached(false, cx));
        cx.notify();
        was
    }

    /// "Andocken": closes the window and shows the terminal in its place, with the keyboard.
    pub(super) fn dock_terminal(&mut self, tab: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.back_in_place(tab, cx).close(cx);
        let Some(index) = self.tabs.position(tab) else {
            return;
        };
        self.show_tab(index, window, cx);
        window.activate_window();
        if self.can_terminal(cx) {
            self.open_terminal(cx);
            self.focus_terminal(window, cx);
        }
    }

    /// A window was closed by the user: its terminal is back in its place.
    pub(super) fn window_gone(&mut self, closed: WindowId, cx: &mut Context<Self>) {
        let gone = self
            .tabs
            .list
            .iter()
            .position(|tab| tab.detached.id() == Some(closed));
        let Some(index) = gone else {
            return;
        };
        self.back_in_place(self.tabs.list[index].id, cx);
        if index == self.tabs.front && self.can_terminal(cx) {
            self.open_terminal(cx);
        }
    }

    /// Brings the window of the front tab's terminal to the front.
    pub(super) fn raise_terminal(&self, cx: &mut Context<Self>) {
        let tab = self.tabs.front();
        let Detached::Window(handle) = tab.detached else {
            return;
        };
        let terminal = tab.terminal.clone();
        // A window that is just closing reports that itself.
        handle
            .update(cx, |_, window, cx| {
                window.activate_window();
                terminal.update(cx, |terminal, cx| terminal.take_keyboard(window, cx));
            })
            .ok();
    }

    /// The tab whose terminal is drawn in this window.
    pub(super) fn tab_in(&self, window: &Window) -> Option<usize> {
        let here = window.window_handle().window_id();
        let mut tabs = self.tabs.list.iter();
        tabs.position(|tab| tab.detached.id() == Some(here))
    }
}

fn options(title: String, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(SIZE.0), px(SIZE.1)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(MINIMUM.0), px(MINIMUM.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            // Sluice draws its own title line.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..WindowOptions::default()
    }
}

/// Tells the shell when a terminal window has been closed.
pub(super) fn follow_closing(shell: WeakEntity<Shell>, cx: &App) -> Subscription {
    cx.on_window_closed(move |cx, closed| {
        let shell = shell.clone();
        // The shell may be the one that closes the window, and is then still busy.
        cx.defer(move |cx| {
            // It is gone when the main window closes; then nothing comes back.
            shell
                .update(cx, |shell, cx| shell.window_gone(closed, cx))
                .ok();
        });
    })
}

//! The terminal of one tab on screen: the grid, what stands in its place while there is no
//! shell, and what the keyboard and the mouse do there.

mod clipboard;
mod input;
mod menu;
mod pointer;

use gpui_kit::{
    AnyElement, AppContext as _, Bounds, Context, ElementInputHandler, Entity, EventEmitter,
    FocusHandle, InteractiveElement as _, IntoElement, Keystroke, MouseButton, ParentElement as _,
    Render, Styled as _, Window, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
    size,
};
use sluice_core::{KeyPress, RemotePath, TerminalSize};

use super::keys::TerminalKey;
use crate::{
    components::{
        ActionButton, ButtonKind, GridContent, GridGeometry, OpenMenu, said, terminal_grid,
    },
    model::{Catalog, Screen, Session, ShellStatus, Terminal, Went},
    strings, theme,
};
use pointer::Pointer;

/// What the terminal asks of the window that owns its tab.
pub(crate) enum TerminalEvent {
    /// Move into a window of its own.
    Detach,
    /// Come back into the main window.
    Dock,
}

/// The terminal of a tab.
pub(crate) struct TerminalView {
    terminal: Entity<Terminal>,
    /// Holds where the terminal is, which its menu can change.
    catalog: Entity<Catalog>,
    focus: FocusHandle,
    /// Where the cells were drawn last.
    grid: Option<GridGeometry>,
    pointer: Pointer,
    /// A pasted text that waits for the user's word.
    paste: Option<String>,
    paste_focus: FocusHandle,
    /// The menu of the right mouse button.
    menu: Option<OpenMenu>,
    /// Whether it is drawn in a window of its own.
    detached: bool,
    /// The question about a paste was given up, and the keyboard may still be on it.
    question_dropped: bool,
}

impl EventEmitter<TerminalEvent> for TerminalView {}

impl TerminalView {
    pub(crate) fn new(
        session: Entity<Session>,
        catalog: Entity<Catalog>,
        cx: &mut Context<Self>,
    ) -> Self {
        let terminal = cx.new(|cx| Terminal::new(session, cx));
        // Not bound to a window: the terminal can be drawn in another one.
        cx.observe(&terminal, |this, _, cx| {
            // What the pointer was over may have moved.
            this.pointer.link = None;
            this.drop_question(cx);
            cx.notify();
        })
        .detach();
        Self {
            terminal,
            catalog,
            focus: cx.focus_handle(),
            grid: None,
            pointer: Pointer::default(),
            paste: None,
            paste_focus: cx.focus_handle(),
            menu: None,
            detached: false,
            question_dropped: false,
        }
    }

    /// See [`Terminal::go_to`].
    pub(crate) fn go_to(&mut self, folder: RemotePath, cx: &mut Context<Self>) -> Went {
        self.terminal
            .update(cx, |terminal, cx| terminal.go_to(folder, cx))
    }

    pub(crate) fn set_detached(&mut self, detached: bool, cx: &mut Context<Self>) {
        self.detached = detached;
        // Its menu belongs to the window it was opened in.
        self.menu = None;
        cx.notify();
    }

    pub(crate) fn has_keyboard(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Whether the keyboard is in the terminal or in its question.
    pub(crate) fn holds_keyboard(&self, window: &Window) -> bool {
        self.has_keyboard(window) || self.paste_focus.is_focused(window)
    }

    pub(crate) fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// A key while the keyboard is here, before anything else sees it. Returns whether it
    /// is used up; the others go on to type their character.
    pub(crate) fn take_key(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match TerminalKey::of(stroke) {
            Some(TerminalKey::Copy) => self.copy(cx),
            Some(TerminalKey::Paste) => self.paste_clipboard(window, cx),
            None => return self.send_key(stroke, cx),
        }
        true
    }

    fn send_key(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let held = stroke.modifiers;
        if held.platform {
            return false;
        }
        let status = self.terminal.read(cx).status();
        let over = matches!(status, ShellStatus::Ended | ShellStatus::Failed(_));
        if over && stroke.key == "enter" {
            self.terminal.update(cx, Terminal::restart);
            return true;
        }
        if held.shift && matches!(stroke.key.as_str(), "pageup" | "pagedown") {
            let back = stroke.key == "pageup";
            self.change(|screen| screen.scroll_page(back), cx);
            return true;
        }
        let press = KeyPress {
            key: &stroke.key,
            control: held.control,
            alt: held.alt,
            shift: held.shift,
            typed: stroke.key_char.as_deref(),
        };
        self.terminal
            .update(cx, |terminal, cx| terminal.key(&press, cx))
    }

    fn change(&self, change: impl FnOnce(&mut Screen), cx: &mut Context<Self>) {
        self.terminal
            .update(cx, |terminal, cx| terminal.change(change, cx));
    }

    /// The cells were drawn here. The shell learns how many fit.
    fn placed(&mut self, grid: GridGeometry, cx: &mut Context<Self>) {
        self.grid = Some(grid);
        let size: TerminalSize = grid.size;
        if self.terminal.read(cx).needs(size, cx) {
            let terminal = self.terminal.clone();
            // Not while the window is being drawn.
            cx.defer(move |cx| terminal.update(cx, |terminal, cx| terminal.fit(size, cx)));
        }
    }

    fn cells(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let terminal = self.terminal.read(cx);
        let content = GridContent {
            screen: terminal
                .screen()
                .map_or_else(Default::default, Screen::image),
            focused: self.focus.is_focused(window),
            marked: self
                .pointer
                .link
                .as_ref()
                .map_or_else(Default::default, |link| link.cells.clone()),
        };
        let (view, focus) = (cx.entity(), self.focus.clone());
        terminal_grid(content, move |grid, window, cx| {
            let room = size(
                grid.cell.width * usize::from(grid.size.columns),
                grid.cell.height * usize::from(grid.size.rows),
            );
            let typed = ElementInputHandler::new(Bounds::new(grid.origin, room), view.clone());
            window.handle_input(&focus, typed, cx);
            Self::watch_pointer(&view, window);
            view.update(cx, |this, cx| this.placed(grid, cx));
        })
        .into_any_element()
    }

    /// What lies over the grid while there is no shell to show.
    fn cover(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let muted = theme::current(cx).colors.muted;
        let cover = div().absolute().inset_0().flex().flex_col().gap(px(8.));
        let terminal = self.terminal.read(cx);
        if *terminal.status() == ShellStatus::Closed && !terminal.connected(cx) {
            let note = strings::SHELL_NOT_CONNECTED;
            return Some(cover.text_color(muted).child(said(note)).into_any_element());
        }
        match terminal.status() {
            ShellStatus::Closed | ShellStatus::Opening => Some(
                cover
                    .text_color(muted)
                    .child(said(strings::SHELL_OPENING))
                    .into_any_element(),
            ),
            ShellStatus::Failed(reason) => {
                let reason = reason.clone();
                let retry = Self::restart_button("shell-retry", strings::RETRY.get(), cx);
                Some(
                    cover
                        .items_start()
                        .child(said(reason))
                        .child(retry)
                        .into_any_element(),
                )
            }
            ShellStatus::Open | ShellStatus::Ended => None,
        }
    }

    fn restart_button(
        id: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, label, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this, _, window, cx| {
                this.terminal.update(cx, Terminal::restart);
                this.take_keyboard(window, cx);
            }))
    }

    /// The line below the last output of a shell that has ended.
    fn ended(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if *self.terminal.read(cx).status() != ShellStatus::Ended {
            return None;
        }
        let muted = theme::current(cx).colors.muted;
        let again = Self::restart_button("shell-new", strings::SHELL_NEW.get(), cx);
        Some(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pt(px(6.))
                .child(said(strings::SHELL_ENDED).text_color(muted))
                .child(again)
                .into_any_element(),
        )
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.return_keyboard(window, cx);
        let pointing = self.pointer.link.is_some() && self.pointer.control;
        let grid = div()
            .id("terminal-grid")
            .test_support()
            .flex_1()
            .min_h_0()
            .relative()
            .map(|this| {
                if pointing {
                    this.cursor_pointer()
                } else {
                    this.cursor_text()
                }
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::open_menu))
            .on_scroll(cx.listener(Self::wheel))
            .child(self.cells(window, cx))
            .children(self.cover(cx));
        div()
            .id("terminal")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .px(px(16.))
            .pt(px(2.))
            .pb(px(12.))
            .child(grid)
            .children(self.ended(cx))
            .children(self.menu.as_ref().map(OpenMenu::element))
    }
}

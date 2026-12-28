//! The menu of the right mouse button: the clipboard and where the terminal is.

use gpui_kit::{Context, MouseDownEvent, Window};
use sluice_core::TerminalPlace;

use super::{TerminalEvent, TerminalView};
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    model::ShellStatus,
    strings,
    views::keys::{self, TerminalKey},
};

impl TerminalView {
    fn menu_item(
        key: TerminalKey,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> MenuItem {
        let view = cx.entity();
        MenuItem::new(key.label(), move |window, cx| {
            view.update(cx, |this, cx| run(this, window, cx));
        })
        .shortcut(Some(keys::label(&key.keys())))
    }

    /// An entry that asks the window for something.
    fn ask(label: &'static str, event: fn() -> TerminalEvent, cx: &Context<Self>) -> MenuLine {
        let view = cx.entity();
        MenuLine::Item(MenuItem::new(label, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(event()));
        }))
    }

    /// Where the terminal can be, with its place ticked.
    fn place_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        if self.detached {
            return vec![Self::ask(strings::DOCK.get(), || TerminalEvent::Dock, cx)];
        }
        let now = self.catalog.read(cx).settings().layout.terminal_place;
        let places = [
            (TerminalPlace::Bottom, strings::TERMINAL_BELOW),
            (TerminalPlace::Left, strings::TERMINAL_LEFT),
            (TerminalPlace::Right, strings::TERMINAL_RIGHT),
        ];
        let mut lines: Vec<_> = places
            .map(|(place, label)| {
                let catalog = self.catalog.clone();
                let item = MenuItem::new(label, move |_, cx| {
                    catalog.update(cx, |catalog, cx| {
                        catalog.change_settings(|s| s.layout.terminal_place = place, cx);
                    });
                });
                MenuLine::Item(item.checked(place == now))
            })
            .into();
        lines.push(MenuLine::Separator);
        lines.push(Self::ask(
            strings::DETACH.get(),
            || TerminalEvent::Detach,
            cx,
        ));
        lines
    }

    /// The menu of the right mouse button.
    pub(super) fn open_menu(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.take_keyboard(window, cx);
        let copy = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| this.copy(cx);
        let copy =
            Self::menu_item(TerminalKey::Copy, copy, cx).enabled(self.selected(cx).is_some());
        let open = *self.terminal.read(cx).status() == ShellStatus::Open;
        let paste = Self::menu_item(TerminalKey::Paste, Self::paste_clipboard, cx).enabled(open);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        let mut lines = vec![
            MenuLine::Item(copy),
            MenuLine::Item(paste),
            MenuLine::Separator,
        ];
        lines.extend(self.place_lines(cx));
        self.menu = Some(OpenMenu::new(
            lines,
            Some(event.position),
            close,
            window,
            cx,
        ));
        cx.notify();
    }
}

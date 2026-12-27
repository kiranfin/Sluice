//! The title line with its menus.

use gpui_kit::{AnyElement, Context, IntoElement as _, Window};

use super::Shell;
use crate::{
    components::{MenuLine, MenuTitle, OpenMenu, title_bar},
    strings,
};

/// The menus of the title line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    File,
    Edit,
    View,
    Server,
    Transfer,
    Help,
}

impl Menu {
    const ALL: [Self; 6] = [
        Self::File,
        Self::Edit,
        Self::View,
        Self::Server,
        Self::Transfer,
        Self::Help,
    ];

    fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::File => ("menu-file", strings::MENU_FILE.get()),
            Self::Edit => ("menu-edit", strings::MENU_EDIT.get()),
            Self::View => ("menu-view", strings::MENU_VIEW.get()),
            Self::Server => ("menu-server", strings::SERVER.get()),
            Self::Transfer => ("menu-transfer", strings::MENU_TRANSFER.get()),
            Self::Help => ("menu-help", strings::MENU_HELP.get()),
        }
    }
}

impl Shell {
    pub(super) fn title(&self, cx: &mut Context<Self>) -> AnyElement {
        let menus = Menu::ALL
            .map(|menu| self.menu_title(menu, cx).into_any_element())
            .into();
        let (tabs, add) = self.tab_bar(cx);
        title_bar(menus, tabs, add, cx)
    }

    fn menu_title(&self, menu: Menu, cx: &mut Context<Self>) -> MenuTitle {
        let (id, label) = menu.name();
        let open = self.menu.as_ref().filter(|(shown, _)| *shown == menu);
        let view = cx.entity();
        let (press, enter) = (view.clone(), view.clone());
        MenuTitle::new(
            id,
            label,
            open.map(|(_, menu)| menu.element()),
            move |_, cx| {
                press.update(cx, |this, _| {
                    this.pressed_menu = this.menu.as_ref().map(|(shown, _)| *shown);
                });
            },
            move |window, cx| {
                view.update(cx, |this, cx| {
                    // The press has already closed the menu, so this click was meant to.
                    if this.pressed_menu.take() != Some(menu) {
                        this.open_menu(menu, window, cx);
                    }
                });
            },
            move |window, cx| {
                enter.update(cx, |this, cx| {
                    let other = this.menu.as_ref().is_some_and(|(shown, _)| *shown != menu);
                    if other {
                        this.open_menu(menu, window, cx);
                    }
                });
            },
        )
    }

    fn open_menu(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        let lines: Vec<MenuLine> = self.menu_lines(menu, cx);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some((menu, OpenMenu::new(lines, None, close, window, cx)));
        cx.notify();
    }
}

//! The title line with its menus.

use gpui_kit::{AnyElement, App, Context, IntoElement as _, SharedString, Window};

use super::{Page, Shell};
use crate::{
    components::{MenuItem, MenuLine, MenuTitle, OpenMenu, title_bar},
    model::{Phase, Transfers},
    strings,
    views::files::Command,
};

/// The menus of the title line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    File,
    Edit,
    View,
    Server,
    Transfer,
}

impl Menu {
    const ALL: [Self; 5] = [
        Self::File,
        Self::Edit,
        Self::View,
        Self::Server,
        Self::Transfer,
    ];

    fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::File => ("menu-file", strings::MENU_FILE),
            Self::Edit => ("menu-edit", strings::MENU_EDIT),
            Self::View => ("menu-view", strings::MENU_VIEW),
            Self::Server => ("menu-server", strings::SERVER),
            Self::Transfer => ("menu-transfer", strings::MENU_TRANSFER),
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
        let lines = self.menu_lines(menu, cx);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some((menu, OpenMenu::new(lines, None, close, window, cx)));
        cx.notify();
    }

    fn menu_lines(&self, menu: Menu, cx: &mut Context<Self>) -> Vec<MenuLine> {
        match menu {
            Menu::File => self.file_lines(cx),
            Menu::Edit => self.edit_lines(cx),
            Menu::View => self.view_lines(cx),
            Menu::Server => self.server_lines(cx),
            Menu::Transfer => self.transfer_lines(cx),
        }
    }

    /// The menu line of something done with the files of the front tab.
    fn command_line(&self, command: Command, cx: &Context<Self>) -> MenuLine {
        command.line(&self.tabs.front().files, self.can(command, cx))
    }

    fn file_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let mut lines = Self::tab_lines(cx);
        let quit = MenuItem::new(strings::QUIT, |_, cx| cx.quit()).shortcut(Some("Alt+F4"));
        lines.extend([
            self.command_line(Command::NewFolder, cx),
            self.command_line(Command::ChooseFolder, cx),
            MenuLine::Separator,
            MenuLine::Item(quit),
        ]);
        lines
    }

    fn edit_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        vec![
            line(Command::Rename),
            line(Command::Delete),
            MenuLine::Separator,
            line(Command::SelectAll),
            line(Command::Deselect),
        ]
    }

    fn tab_lines(cx: &mut Context<Self>) -> Vec<MenuLine> {
        let open = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.add_tab(None, window, cx);
        };
        let close = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.close_tab(this.tabs.front, window, cx);
        };
        let open = Self::item(strings::NEW_TAB, open, cx).shortcut(Some(strings::KEY_NEW_TAB));
        let close = Self::item(strings::CLOSE_TAB, close, cx);
        let close = close.shortcut(Some(strings::KEY_CLOSE_TAB));
        vec![
            MenuLine::Item(open),
            MenuLine::Item(close),
            MenuLine::Separator,
        ]
    }

    fn view_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let toggle_hidden = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.toggle_hidden(cx);
        };
        let hidden = Self::item(strings::SHOW_HIDDEN, toggle_hidden, cx)
            .checked(self.catalog.read(cx).settings().show_hidden);
        let toggle_queue = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.toggle_queue(cx);
        };
        let queue = Self::item(strings::TRANSFERS, toggle_queue, cx)
            .checked(self.transfers.read(cx).is_open())
            .enabled(self.page == Page::Files);
        let showing = self.page == Page::Gallery;
        let back = if showing { Page::Files } else { Page::Gallery };
        let gallery = Self::item(
            strings::PAGE_GALLERY,
            move |this, _, cx| this.show(back, cx),
            cx,
        )
        .checked(showing);
        let next = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let next = (this.tabs.front + 1) % this.tabs.list.len();
            this.show_tab(next, window, cx);
        };
        let next = Self::item(strings::NEXT_TAB, next, cx)
            .shortcut(Some(strings::KEY_NEXT_TAB))
            .enabled(self.tabs.list.len() > 1);
        vec![
            MenuLine::Item(hidden),
            MenuLine::Item(queue),
            MenuLine::Separator,
            MenuLine::Item(next),
            MenuLine::Separator,
            self.command_line(Command::Refresh, cx),
            MenuLine::Separator,
            MenuLine::Item(gallery),
        ]
    }

    fn server_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let servers = self.catalog.read(cx).servers().to_vec();
        let mut lines: Vec<_> = servers
            .into_iter()
            .map(|server| {
                let open = self.chosen_in_front(&server.id, cx) && self.live(cx);
                let connect =
                    move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                        this.connect(server.id.clone(), false, window, cx);
                    };
                MenuLine::Item(Self::item(server.name, connect, cx).checked(open))
            })
            .collect();
        if !lines.is_empty() {
            lines.push(MenuLine::Separator);
        }
        let idle = matches!(self.tabs.front().session.read(cx).phase(), Phase::Idle);
        let leave = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.disconnect_tab(this.tabs.front().id, cx);
        };
        let disconnect = Self::item(strings::DISCONNECT, leave, cx).enabled(!idle);
        let manage = Self::item(strings::MANAGE_SERVERS, Self::manage_chosen, cx);
        lines.extend([MenuLine::Item(disconnect), MenuLine::Item(manage)]);
        lines
    }

    fn transfer_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        let mut lines = vec![
            line(Command::UploadAll),
            line(Command::Upload),
            line(Command::Download),
            MenuLine::Separator,
            line(Command::LinkFolders),
            MenuLine::Separator,
        ];
        let transfers = self.transfers.read(cx);
        let (active, all) = (transfers.active(), transfers.items().len());
        let clear = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.transfers.update(cx, Transfers::clear_finished);
        };
        let cancel = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.transfers.update(cx, Transfers::cancel_all);
        };
        let clear = Self::item(strings::CLEAR_FINISHED, clear, cx).enabled(all > active);
        let cancel = Self::item(strings::CANCEL_ALL, cancel, cx).enabled(active > 0);
        lines.extend([MenuLine::Item(clear), MenuLine::Item(cancel)]);
        lines
    }

    pub(super) fn item(
        label: impl Into<SharedString>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> MenuItem {
        let view = cx.entity();
        MenuItem::new(label, move |window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| run(this, window, cx));
        })
    }

    fn toggle_hidden(&mut self, cx: &mut Context<Self>) {
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(|settings| settings.show_hidden = !settings.show_hidden, cx);
        });
    }

    pub(super) fn toggle_queue(&mut self, cx: &mut Context<Self>) {
        self.transfers.update(cx, Transfers::toggle_open);
    }
}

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
        let server = self.session.read(cx).server(cx);
        let title: SharedString = match (self.page, server) {
            (Page::Files, Some(server)) => strings::window_title(&server.name).into(),
            _ => strings::APP_NAME.into(),
        };
        title_bar(menus, title, cx)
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
        let line = |command: Command| command.line(&self.files, self.can(command, cx));
        match menu {
            Menu::File => vec![
                line(Command::NewFolder),
                line(Command::ChooseFolder),
                MenuLine::Separator,
                MenuLine::Item(
                    MenuItem::new(strings::QUIT, |_, cx| cx.quit()).shortcut(Some("Alt+F4")),
                ),
            ],
            Menu::Edit => vec![
                line(Command::Rename),
                line(Command::Delete),
                MenuLine::Separator,
                line(Command::SelectAll),
                line(Command::Deselect),
            ],
            Menu::View => self.view_lines(cx),
            Menu::Server => self.server_lines(cx),
            Menu::Transfer => self.transfer_lines(cx),
        }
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
        vec![
            MenuLine::Item(hidden),
            MenuLine::Item(queue),
            MenuLine::Separator,
            Command::Refresh.line(&self.files, self.can(Command::Refresh, cx)),
            MenuLine::Separator,
            MenuLine::Item(gallery),
        ]
    }

    fn server_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let servers = self.catalog.read(cx).servers().to_vec();
        let mut lines: Vec<_> = servers
            .into_iter()
            .map(|server| {
                let open = self.connected_to(&server.id, cx) && self.live(cx);
                let connect = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                    this.connect(server.id.clone(), cx);
                };
                MenuLine::Item(Self::item(server.name, connect, cx).checked(open))
            })
            .collect();
        if !lines.is_empty() {
            lines.push(MenuLine::Separator);
        }
        let idle = matches!(self.session.read(cx).phase(), Phase::Idle);
        let leave = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| this.leave(cx);
        let disconnect = Self::item(strings::DISCONNECT, leave, cx).enabled(!idle);
        let manage = Self::item(strings::MANAGE_SERVERS, Self::manage_chosen, cx);
        lines.extend([MenuLine::Item(disconnect), MenuLine::Item(manage)]);
        lines
    }

    fn transfer_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let line = |command: Command| command.line(&self.files, self.can(command, cx));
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

    fn item(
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

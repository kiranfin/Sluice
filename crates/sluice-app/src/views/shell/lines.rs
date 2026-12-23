//! What stands in the menus of the title line.

use gpui_kit::{App, Context, SharedString, Window};
use sluice_core::Settings;

use super::{Page, Shell, closing::Leave, menus::Menu};
use crate::{
    components::{MenuItem, MenuLine},
    model::{Phase, Transfers},
    strings,
    views::{
        files::Command,
        keys::Action,
        settings::{DENSITIES, SCHEMES, SettingsPage},
    },
};

/// The key Windows itself closes a window with.
const QUIT_KEYS: &str = "Alt+F4";

impl Shell {
    pub(super) fn menu_lines(&self, menu: Menu, cx: &mut Context<Self>) -> Vec<MenuLine> {
        match menu {
            Menu::File => self.file_lines(cx),
            Menu::Edit => self.edit_lines(cx),
            Menu::View => self.view_lines(cx),
            Menu::Server => self.server_lines(cx),
            Menu::Transfer => self.transfer_lines(cx),
            Menu::Help => Self::help_lines(cx),
        }
    }

    /// The menu line of something done with the files of the front tab.
    fn command_line(&self, command: Command, cx: &Context<Self>) -> MenuLine {
        command.line(&self.tabs.front().files, self.can(command, cx))
    }

    /// An entry for what also has keys of its own.
    pub(super) fn action_item(action: Action, cx: &Context<Self>) -> MenuItem {
        let run = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.act(action, false, window, cx);
        };
        Self::item(action.label(), run, cx).shortcut(Some(action.keys().label()))
    }

    fn file_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let new_server = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.manage(None, window, cx);
        };
        let import = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.managing = true;
            this.servers
                .update(cx, |servers, cx| servers.open_with_import(window, cx));
            cx.notify();
        };
        let quit = MenuItem::new(strings::QUIT, |_, cx| cx.quit());
        let settings = Self::action_item(Action::Settings, cx);
        vec![
            MenuLine::Item(Self::action_item(Action::NewTab, cx)),
            MenuLine::Item(Self::action_item(Action::CloseTab, cx)),
            self.command_line(Command::ChooseFolder, cx),
            self.command_line(Command::TypePath, cx),
            MenuLine::Separator,
            MenuLine::Item(Self::action_item(Action::Servers, cx)),
            MenuLine::Item(Self::item(strings::NEW_SERVER, new_server, cx)),
            MenuLine::Item(Self::item(strings::IMPORT, import, cx)),
            MenuLine::Separator,
            MenuLine::Item(settings),
            MenuLine::Separator,
            MenuLine::Item(quit.shortcut(Some(QUIT_KEYS.into()))),
        ]
    }

    fn edit_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        vec![
            line(Command::Edit),
            line(Command::Rename),
            line(Command::Delete),
            line(Command::NewFolder),
            MenuLine::Separator,
            line(Command::SelectAll),
            line(Command::Deselect),
        ]
    }

    /// An entry with a tick that changes a setting.
    fn setting_item(
        label: &'static str,
        ticked: bool,
        change: impl Fn(&mut Settings) + 'static,
        cx: &Context<Self>,
    ) -> MenuItem {
        let run = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            this.catalog
                .update(cx, |catalog, cx| catalog.change_settings(&change, cx));
        };
        Self::item(label, run, cx).checked(ticked)
    }

    fn look_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let look = self.catalog.read(cx).settings().appearance;
        let mut lines = vec![MenuLine::Heading(strings::SCHEME.into())];
        lines.extend(SCHEMES.map(|(scheme, label)| {
            let change = move |settings: &mut Settings| settings.appearance.scheme = scheme;
            MenuLine::Item(Self::setting_item(label, look.scheme == scheme, change, cx))
        }));
        lines.push(MenuLine::Separator);
        lines.push(MenuLine::Heading(strings::DENSITY.into()));
        lines.extend(DENSITIES.map(|(density, label)| {
            let change = move |settings: &mut Settings| settings.appearance.density = density;
            MenuLine::Item(Self::setting_item(
                label,
                look.density == density,
                change,
                cx,
            ))
        }));
        lines
    }

    /// The entries for what the lower area shows.
    fn lower_lines(&self, cx: &Context<Self>) -> [MenuItem; 2] {
        let queue = Self::item(strings::TRANSFERS, Self::toggle_queue, cx)
            .checked(self.queue_shown(cx))
            .enabled(self.page == Page::Files);
        let terminal = Self::item(strings::TERMINAL, Self::toggle_terminal, cx)
            .shortcut(Some(Action::Terminal.keys().label()))
            .checked(self.terminal_shown(cx))
            .enabled(self.can_terminal(cx));
        [queue, terminal]
    }

    fn view_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let settings = self.catalog.read(cx).settings();
        let (sidebar, hidden) = (settings.layout.sidebar, settings.show_hidden);
        let sidebar = Self::setting_item(
            strings::SIDEBAR,
            sidebar,
            |settings| settings.layout.sidebar = !settings.layout.sidebar,
            cx,
        );
        let [queue, terminal] = self.lower_lines(cx);
        let hidden = Self::action_item(Action::ShowHidden, cx).checked(hidden);
        let next = Self::action_item(Action::NextTab, cx).enabled(self.tabs.list.len() > 1);
        let showing = self.page == Page::Gallery;
        let back = if showing { Page::Files } else { Page::Gallery };
        let gallery = Self::item(
            strings::PAGE_GALLERY,
            move |this, _, cx| this.show(back, cx),
            cx,
        )
        .checked(showing);
        let mut lines = vec![MenuLine::Item(sidebar), MenuLine::Item(queue)];
        lines.extend(self.offers_terminal(cx).then_some(MenuLine::Item(terminal)));
        lines.extend([
            MenuLine::Item(hidden),
            MenuLine::Separator,
            MenuLine::Item(next),
            MenuLine::Separator,
        ]);
        lines.extend(self.look_lines(cx));
        lines.extend([
            MenuLine::Separator,
            self.command_line(Command::Refresh, cx),
            MenuLine::Separator,
            MenuLine::Item(gallery),
        ]);
        lines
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
        let leave = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.leave(this.tabs.front, Leave::Disconnect, window, cx);
        };
        let disconnect = Self::item(strings::DISCONNECT, leave, cx).enabled(!idle);
        let manage = Self::action_item(Action::Servers, cx);
        lines.extend([MenuLine::Item(disconnect), MenuLine::Item(manage)]);
        lines
    }

    fn transfer_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        let mut lines = vec![
            line(Command::UploadAll),
            MenuLine::Separator,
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
        let cancel = Self::item(strings::CANCEL_ALL, cancel, cx).enabled(active > 0);
        let clear = Self::item(strings::CLEAR_FINISHED, clear, cx).enabled(all > active);
        lines.extend([MenuLine::Item(cancel), MenuLine::Item(clear)]);
        lines
    }

    fn help_lines(cx: &mut Context<Self>) -> Vec<MenuLine> {
        let keys = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.settings.update(cx, |settings, cx| {
                settings.show(SettingsPage::Keys, window, cx);
            });
        };
        let about = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.settings
                .update(cx, |settings, cx| settings.about(window, cx));
        };
        vec![
            MenuLine::Item(Self::item(strings::PAGE_KEYS, keys, cx)),
            MenuLine::Item(Self::item(strings::ABOUT, about, cx)),
        ]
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

    pub(super) fn toggle_hidden(&mut self, cx: &mut Context<Self>) {
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(|settings| settings.show_hidden = !settings.show_hidden, cx);
        });
    }
}

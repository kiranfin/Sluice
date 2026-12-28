//! What stands in the menus of the title line.

use gpui_kit::{App, Context, SharedString, Window};
use sluice_core::{Settings, grouped};

use super::{Shell, closing::Leave, menus::Menu};
use crate::{
    components::{MenuItem, MenuLine},
    model::{Phase, Transfers},
    strings,
    views::{
        files::Command,
        keys::Action,
        settings::{DENSITIES, SettingsPage, schemes},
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
        command.line(&self.tabs.front().files, self.can(command, cx), cx)
    }

    /// An entry for what also has keys of its own.
    pub(super) fn action_item(action: Action, cx: &Context<Self>) -> MenuItem {
        let run = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.act(action, false, window, cx);
        };
        Self::item(action.label(), run, cx).shortcut(action.written(cx))
    }

    fn file_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let quit = Self::item(strings::QUIT, Self::quit, cx);
        let settings = Self::action_item(Action::Settings, cx);
        vec![
            MenuLine::Item(Self::action_item(Action::NewTab, cx)),
            MenuLine::Item(Self::action_item(Action::CloseTab, cx)),
            self.command_line(Command::ChooseFolder, cx),
            self.command_line(Command::TypePath, cx),
            MenuLine::Separator,
            MenuLine::Item(Self::action_item(Action::Servers, cx)),
            MenuLine::Item(Self::action_item(Action::NewServer, cx)),
            MenuLine::Item(Self::action_item(Action::Import, cx)),
            MenuLine::Separator,
            MenuLine::Item(settings),
            MenuLine::Separator,
            MenuLine::Item(quit.shortcut(Some(QUIT_KEYS.into()))),
        ]
    }

    fn edit_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        vec![
            line(Command::Preview),
            line(Command::Edit),
            line(Command::Rename),
            line(Command::Delete),
            line(Command::NewFolder),
            MenuLine::Separator,
            line(Command::CopyPath),
            line(Command::CopyScp),
            line(Command::CopyWeb),
            MenuLine::Separator,
            line(Command::Permissions),
            MenuLine::Separator,
            line(Command::SelectAll),
            line(Command::Deselect),
            MenuLine::Separator,
            line(Command::Filter),
            MenuLine::Item(Self::action_item(Action::Search, cx)),
        ]
    }

    /// An entry with a tick that changes a setting.
    fn setting_item(
        label: impl Into<SharedString>,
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
        let catalog = self.catalog.read(cx);
        let look = catalog.settings().appearance.clone();
        let offered = schemes(catalog.schemes());
        let mut lines = vec![MenuLine::Heading(strings::SCHEME.into())];
        lines.extend(offered.into_iter().map(|(scheme, label)| {
            let chosen = look.scheme == scheme;
            let change = move |settings: &mut Settings| settings.appearance.scheme = scheme.clone();
            MenuLine::Item(Self::setting_item(label, chosen, change, cx))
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

    /// The entries for the transfers and the terminal.
    fn lower_lines(&self, cx: &Context<Self>) -> [MenuItem; 3] {
        let queue =
            Self::item(strings::TRANSFERS, Self::toggle_queue, cx).checked(self.queue_shown(cx));
        let terminal = Self::item(strings::TERMINAL, Self::toggle_terminal, cx)
            .shortcut(Action::Terminal.written(cx))
            .checked(self.terminal_shown(cx))
            .enabled(self.can_terminal(cx));
        let own = Self::action_item(Action::DetachTerminal, cx)
            .checked(self.front_detached())
            .enabled(self.can_terminal(cx) || self.front_detached());
        [queue, terminal, own]
    }

    fn view_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let settings = self.catalog.read(cx).settings();
        let (sidebar, hidden) = (settings.layout.sidebar, settings.show_hidden);
        let sidebar = Self::setting_item(
            strings::SIDEBAR,
            sidebar,
            move |settings| settings.layout.sidebar = !sidebar,
            cx,
        );
        let [queue, terminal, own] = self.lower_lines(cx);
        let hidden = Self::action_item(Action::ShowHidden, cx).checked(hidden);
        let next = Self::action_item(Action::NextTab, cx).enabled(self.tabs.list.len() > 1);
        let mut lines = vec![MenuLine::Item(sidebar), MenuLine::Item(queue)];
        if self.offers_terminal(cx) {
            lines.extend([MenuLine::Item(terminal), MenuLine::Item(own)]);
        }
        lines.extend([
            MenuLine::Item(hidden),
            MenuLine::Separator,
            MenuLine::Item(next),
            MenuLine::Separator,
        ]);
        lines.extend(self.look_lines(cx));
        lines.extend([MenuLine::Separator, self.command_line(Command::Refresh, cx)]);
        lines
    }

    /// The saved servers, each group below its name.
    fn connect_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let servers = self.catalog.read(cx).servers().to_vec();
        let mut lines = Vec::new();
        for group in grouped(&servers) {
            if let Some(name) = group.name {
                if !lines.is_empty() {
                    lines.push(MenuLine::Separator);
                }
                lines.push(MenuLine::Heading(name.to_owned().into()));
            }
            lines.extend(group.servers.into_iter().map(|(_, server)| {
                let open = self.chosen_in_front(&server.id, cx) && self.live(cx);
                let id = server.id.clone();
                let connect =
                    move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                        this.connect(id.clone(), false, window, cx);
                    };
                MenuLine::Item(Self::item(server.name.clone(), connect, cx).checked(open))
            }));
        }
        lines
    }

    fn server_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let mut lines = self.connect_lines(cx);
        if !lines.is_empty() {
            lines.push(MenuLine::Separator);
        }
        lines.extend(self.run_lines(cx));
        lines.extend([
            self.command_line(Command::Pack, cx),
            self.command_line(Command::Unpack, cx),
            MenuLine::Separator,
        ]);
        let idle = matches!(self.tabs.front().session.read(cx).phase(), Phase::Idle);
        let leave = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.leave(this.tabs.front, Leave::Disconnect, window, cx);
        };
        let disconnect = Self::item(strings::DISCONNECT, leave, cx).enabled(!idle);
        let manage = Self::action_item(Action::Servers, cx);
        lines.extend([MenuLine::Item(disconnect), MenuLine::Item(manage)]);
        lines
    }

    /// The commands of the server in front, while it is connected.
    fn run_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let commands = self.server_commands(cx);
        if commands.is_empty() {
            return Vec::new();
        }
        let mut lines = vec![MenuLine::Heading(strings::COMMANDS_TITLE.into())];
        lines.extend(commands.iter().map(|command| {
            let started = command.clone();
            let run = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                this.run_command(started.clone(), window, cx);
            };
            MenuLine::Item(Self::item(command.name.clone(), run, cx))
        }));
        lines.push(MenuLine::Separator);
        lines
    }

    fn transfer_lines(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let line = |command| self.command_line(command, cx);
        let mut lines = vec![
            line(Command::UploadAll),
            line(Command::Compare),
            line(Command::SearchServer),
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
            let show = !catalog.settings().show_hidden;
            catalog.change_settings(|settings| settings.show_hidden = show, cx);
        });
    }
}

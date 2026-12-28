//! The window and what it keeps: the tabs, what lies over the page and what every part of
//! it shares.

mod after_status;
mod after_upload;
mod archiving;
mod closing;
mod connect;
mod dock;
mod edit_dialog;
mod editing;
mod frame;
mod from_editor;
mod lines;
mod log;
mod login;
mod menus;
mod notify;
mod output;
mod overlays;
mod queue;
mod quitting;
mod running;
mod saving;
mod search;
mod shortcuts;
mod sidebar;
mod status_bar;
mod tab_bar;
mod tabs;
mod terminal_place;
mod terminal_window;
mod toolbar;

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, FocusHandle, Subscription,
    Window,
};
use sluice_core::ServerId;

use super::{
    diff::DiffView,
    editor::EditorView,
    keys,
    search::SearchDialog,
    servers::{Servers, ServersEvent},
    settings::SettingsDialog,
    sudo::SudoDialog,
    versions::VersionsView,
};
use crate::{
    components::{OpenMenu, strip},
    model::{Archives, Catalog, Edits, Phase, Transfers},
    services::Services,
    theme,
};
use closing::Closing;
use dock::Lower;
use log::Following;
use menus::Menu;
use quitting::Quitting;
use running::Running;
use tabs::Tabs;
use terminal_place::TerminalDock;

/// Root view of the app.
pub struct Shell {
    services: Services,
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    edits: Entity<Edits>,
    /// The server commands and their output.
    running: Running,
    /// The followed files.
    following: Following,
    /// What is packed and unpacked on the servers.
    archives: Entity<Archives>,
    tabs: Tabs,
    /// What the lower area shows.
    lower: Lower,
    /// Where the terminal is.
    terminal_dock: TerminalDock,
    /// Whether the server management lies over the page.
    managing: bool,
    servers: Entity<Servers>,
    /// The settings and about dialogs.
    settings: Entity<SettingsDialog>,
    search: Entity<SearchDialog>,
    /// The editor inside Sluice, which lies over the page while a file is open in it.
    editor: Entity<EditorView>,
    /// The differences of two versions, over whatever asked for them.
    diff: Entity<DiffView>,
    /// The earlier versions of a server file.
    versions: Entity<VersionsView>,
    /// What `sudo` asks for.
    sudo: Entity<SudoDialog>,
    /// The open menu of the title line.
    menu: Option<(Menu, OpenMenu)>,
    /// The menu that was open when the button went down on a menu title.
    pressed_menu: Option<Menu>,
    /// The open menu of the right mouse button on a tab or a server.
    context: Option<OpenMenu>,
    /// The tab that is only closed after a question.
    closing: Option<Closing>,
    quitting: Quitting,
    closing_focus: FocusHandle,
    edit_focus: FocusHandle,
    /// Where the keyboard goes back to once the question about an edit closes.
    edit_return: Option<FocusHandle>,
    /// The window of the app, beside which terminals can have their own.
    main: AnyWindowHandle,
    _keys: Subscription,
    _closed_windows: Subscription,
}

impl Shell {
    /// The app as it starts: with the tabs of last time, and without a server with the form
    /// for one.
    #[must_use]
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let catalog = cx.new(|_| Catalog::load(services.store.clone()));
        // Before the first frame, so that nothing jumps.
        let loaded = catalog.read(cx);
        let look = loaded.settings().appearance.clone();
        theme::apply(look.clone(), loaded.schemes().palette(&look), cx);
        keys::follow(catalog.read(cx).settings().shortcuts.clone(), cx);
        let transfers = cx.new(|cx| Transfers::new(catalog.clone(), cx));
        let (settings, search) = Self::dialogs(&services, &catalog, &transfers, window, cx);
        let servers = cx.new(|cx| Servers::new(services.clone(), catalog.clone(), window, cx));
        Self::follow_other_instances(window, cx);
        Self::guard_closing(window, cx);
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        Self::follow_queue_end(&transfers, window, cx);
        Self::follow_login_wishes(&transfers, window, cx);
        let edits = cx.new(|_| Edits::new(services.clone(), catalog.clone()));
        let following = Following::new(window, cx);
        let running = Running::new(&services, &catalog, &transfers, cx);
        let logs = &following.logs;
        let (editor, sudo) =
            Self::editor_dialogs(&edits, &catalog, &running.saves, logs, window, cx);
        let (diff, versions) = Self::version_dialogs(&services, &catalog, &transfers, cx);
        Self::follow_servers(&catalog, &servers, window, cx);
        let keys = Self::follow_keys(cx);
        let place = catalog.read(cx).settings().layout.terminal_place;
        Self::follow_uploads(&transfers, &running.runs, window, cx);
        let archives = Self::follow_archives(window, cx);
        let mut this = Self {
            services,
            catalog,
            transfers,
            edits,
            running,
            following,
            archives,
            tabs: Tabs::default(),
            lower: Lower::default(),
            terminal_dock: TerminalDock::new(place),
            managing: false,
            servers,
            settings,
            search,
            editor,
            diff,
            versions,
            sudo,
            menu: None,
            pressed_menu: None,
            context: None,
            closing: None,
            quitting: Quitting::default(),
            closing_focus: cx.focus_handle(),
            edit_focus: cx.focus_handle(),
            edit_return: None,
            main: window.window_handle(),
            _keys: keys,
            _closed_windows: terminal_window::follow_closing(cx.entity().downgrade(), cx),
        };
        this.begin(window, cx);
        this
    }

    /// The tabs of last time, or the form for a first server.
    fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.restore_tabs(window, cx);
        if self.catalog.read(cx).servers().is_empty() {
            self.manage(None, window, cx);
        }
    }

    /// Hears every key first, for the shortcuts that work anywhere.
    fn follow_keys(cx: &mut Context<Self>) -> Subscription {
        let view = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            // The shell is gone when the window closes; then there is nothing to switch.
            view.update(cx, |this, cx| this.shortcut(&event.keystroke, window, cx))
                .ok();
        })
    }

    /// Follows what is saved about servers and settings, and the form that changes it.
    fn follow_servers(
        catalog: &Entity<Catalog>,
        servers: &Entity<Servers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.observe_in(catalog, window, |this, _, window, cx| {
            this.follow_settings(cx);
            this.follow_place(window, cx);
            this.forget_removed(window, cx);
            this.watch_folders(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(servers, window, |this, _, event, window, cx| {
            this.managed(event, window, cx);
        })
        .detach();
    }

    /// Another instance may have saved something while this one was in the background.
    fn follow_other_instances(window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.catalog.update(cx, Catalog::reload);
            }
        })
        .detach();
    }

    /// Puts changed keys, a changed color scheme, row height or font in force.
    fn follow_settings(&self, cx: &mut Context<Self>) {
        keys::follow(self.catalog.read(cx).settings().shortcuts.clone(), cx);
        let catalog = self.catalog.read(cx);
        let look = catalog.settings().appearance.clone();
        // The colors also change when the file of an own scheme is read again.
        let colors = catalog.schemes().palette(&look);
        let shown = theme::current(cx);
        if look != shown.appearance || colors != shown.colors {
            theme::apply(look, colors, cx);
        }
    }

    /// Opens the server management on `server`, or on an empty form.
    fn manage(&mut self, server: Option<&ServerId>, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = true;
        self.servers
            .update(cx, |servers, cx| servers.open(server, window, cx));
        cx.notify();
    }

    /// Opens the server management where the pairs and bookmarks of `server` are.
    fn manage_folders(&mut self, server: &ServerId, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = true;
        self.servers.update(cx, |servers, cx| {
            servers.open_at_folders(server, window, cx);
        });
        cx.notify();
    }

    /// Opens the server management on the server of the front tab, or else on the first.
    fn manage_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.catalog.read(cx).servers().first();
        let first = first.map(|server| server.id.clone());
        let chosen = self.tabs.front().session.read(cx).chosen().cloned();
        self.manage(chosen.or(first).as_ref(), window, cx);
    }

    fn managed(&mut self, event: &ServersEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = false;
        if let ServersEvent::Connect(id) = event {
            self.connect(id.clone(), false, window, cx);
        }
        cx.notify();
    }

    /// Opens the server management with the import.
    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = true;
        self.servers
            .update(cx, |servers, cx| servers.open_with_import(window, cx));
        cx.notify();
    }

    /// Whether the front tab is for this server.
    fn chosen_in_front(&self, id: &ServerId, cx: &App) -> bool {
        self.tabs.front().session.read(cx).chosen() == Some(id)
    }

    /// Whether the connection of the front tab is open.
    fn live(&self, cx: &App) -> bool {
        let session = self.tabs.front().session.read(cx);
        matches!(session.phase(), Phase::Connected(_))
    }

    /// A data file that could not be read or written.
    fn problem(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let problem = self.catalog.read(cx).problem()?.clone();
        Some(strip(problem, None, cx))
    }
}

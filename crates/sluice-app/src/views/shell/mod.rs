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
mod focus;
mod follow_settings;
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
mod sidebar_keys;
mod start;
mod status_bar;
mod tab_bar;
mod tabs;
mod terminal_place;
mod terminal_window;
mod toolbar;
mod updating;

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, FocusHandle, Subscription,
    Window,
};
use sluice_core::ServerId;

use super::{
    areas,
    changelog::Changelog,
    diff::DiffView,
    editor::EditorView,
    overview::Overview,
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
};
use closing::Closing;
use dock::Lower;
use log::Following;
use menus::Menu;
use quitting::Quitting;
use running::Running;
use sidebar::Sidebar;
use tabs::Tabs;
use terminal_place::TerminalDock;
use updating::Updating;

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
    /// The list of the servers.
    sidebar: Sidebar,
    /// The keyboard stop of the lower area.
    lower_focus: FocusHandle,
    /// Where the terminal is.
    terminal_dock: TerminalDock,
    /// Whether the server management lies over the page.
    managing: bool,
    servers: Entity<Servers>,
    /// The settings and about dialogs.
    settings: Entity<SettingsDialog>,
    search: Entity<SearchDialog>,
    /// Every key there is.
    overview: Entity<Overview>,
    /// What changed in every version.
    changelog: Entity<Changelog>,
    /// The editor inside Sluice, which lies over the page while a file is open in it.
    editor: Entity<EditorView>,
    /// The differences of two versions, over whatever asked for them.
    diff: Entity<DiffView>,
    /// The earlier versions of a server file.
    versions: Entity<VersionsView>,
    /// What `sudo` asks for.
    sudo: Entity<SudoDialog>,
    /// Newer versions of Sluice.
    updating: Updating,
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
        let catalog = Self::load(&services, cx);
        let transfers = cx.new(|cx| Transfers::new(catalog.clone(), cx));
        let updating = Self::updating(&services, &catalog, window, cx);
        let (settings, search, overview) =
            Self::dialogs(&services, &catalog, &transfers, &updating.model, window, cx);
        let changelog = Self::changelog_dialog(cx);
        let servers = cx.new(|cx| Servers::new(services.clone(), catalog.clone(), window, cx));
        Self::follow_other_instances(window, cx);
        Self::guard_closing(window, cx);
        Self::follow_transfers(&transfers, window, cx);
        let edits = cx.new(|_| Edits::new(services.clone(), catalog.clone()));
        let following = Following::new(window, cx);
        let running = Running::new(&services, &catalog, &transfers, cx);
        let (saves, logs) = (&running.saves, &following.logs);
        let (editor, sudo) = Self::editor_dialogs(&edits, &catalog, saves, logs, window, cx);
        let (diff, versions) = Self::version_dialogs(&services, &catalog, &transfers, cx);
        Self::follow_servers(&catalog, &servers, window, cx);
        let keys = Self::follow_keys(cx);
        let place = catalog.read(cx).settings().layout.terminal_place;
        Self::follow_uploads(&transfers, &running.runs, window, cx);
        let mut this = Self {
            services,
            catalog,
            transfers,
            edits,
            running,
            following,
            archives: Self::follow_archives(window, cx),
            tabs: Tabs::default(),
            lower: Lower::default(),
            sidebar: Sidebar::new(cx),
            lower_focus: areas::stop(areas::LOWER, cx),
            terminal_dock: TerminalDock::new(place),
            managing: false,
            servers,
            settings,
            search,
            overview,
            changelog,
            editor,
            diff,
            versions,
            sudo,
            updating,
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
        this.keep_keyboard(window, cx);
        this.begin(window, cx);
        this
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
            this.follow_settings(window, cx);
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

    /// Follows the queue: what it shows, how it ends and whom it asks to log in.
    fn follow_transfers(
        transfers: &Entity<Transfers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.observe(transfers, |_, _, cx| cx.notify()).detach();
        Self::follow_queue_end(transfers, window, cx);
        Self::follow_login_wishes(transfers, window, cx);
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

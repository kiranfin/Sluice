//! An app with an invented server, its own data folder and passwords in memory.

pub mod archives;
mod desktop;
pub mod fakes;
mod follows;
mod login;
mod queries;
mod rights;
mod runs;
mod searches;
pub mod server;
mod shells;
mod spoken;
pub mod sudo;
pub mod updates;
mod watch;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use desktop::{FakeBin, FakeEditor};
pub use fakes::{FakeConnector, MemorySecrets};
use gpui_kit::{
    AppContext as _, ExternalPaths, FileDropEvent, Modifiers, MouseButton, NavigationDirection,
    ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    base::Root,
    point, px, size,
    test::{ClickOptions, TestWindowExt},
};
use server::FakeServer;
use sluice_app::{
    app,
    services::{Services, UpdateServices},
    views::Shell,
};
use sluice_core::{ServerId, Store, UiLanguage};
use updates::{FakeInstaller, FakeReleases};
pub use watch::FakeWatcher;

pub const PASSWORD: &str = "made-up-password";
pub const FINGERPRINT: &str = "SHA256:fake-server-key";

/// A folder below the system temp folder, removed when dropped.
pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("sluice-ui-{}", ServerId::new().0));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Everything a test needs to know about its app.
pub struct World {
    pub folder: TempFolder,
    pub secrets: Arc<MemorySecrets>,
    pub connector: Arc<FakeConnector>,
    pub bin: Arc<FakeBin>,
    pub editor: Arc<FakeEditor>,
    pub watcher: Arc<FakeWatcher>,
    pub releases: Arc<FakeReleases>,
    pub installer: Arc<FakeInstaller>,
    /// The installer that would start once Sluice has ended.
    pub setup: Arc<Mutex<Option<PathBuf>>>,
    /// What Windows speaks. German, so that the tests do not depend on the PC.
    pub windows_speaks: UiLanguage,
}

impl World {
    pub fn new() -> Self {
        let folder = TempFolder::new();
        fs::create_dir_all(folder.0.join("home")).unwrap();
        Self {
            folder,
            secrets: Arc::default(),
            connector: Arc::default(),
            bin: Arc::default(),
            editor: Arc::default(),
            watcher: Arc::default(),
            releases: Arc::default(),
            installer: Arc::default(),
            setup: Arc::default(),
            windows_speaks: UiLanguage::German,
        }
    }

    pub fn server(&self) -> &FakeServer {
        &self.connector.server
    }

    /// The files of the server `db`.
    pub fn db(&self) -> &FakeServer {
        &self.connector.db
    }

    /// The local folder of the linked pair.
    pub fn site(&self) -> PathBuf {
        self.folder.0.join("home").join("site")
    }

    /// Writes a file into the local folder of the pair.
    pub fn write_local(&self, name: &str, content: &str) {
        fs::create_dir_all(self.site()).unwrap();
        fs::write(self.site().join(name), content).unwrap();
    }

    /// One saved server whose folder `site` belongs to `/srv`.
    pub fn seed_linked_server(&self) {
        self.seed_server();
        fs::create_dir_all(self.site()).unwrap();
        let mut servers: serde_json::Value =
            serde_json::from_str(&self.saved("servers.json")).unwrap();
        servers[0]["local_dir"] = self.site().to_string_lossy().into_owned().into();
        servers[0]["remote_dir"] = "/srv".into();
        self.seed("servers.json", &servers.to_string());
    }

    /// Writes a file of the data folder before the app starts.
    pub fn seed(&self, file: &str, content: &str) {
        fs::write(self.folder.0.join(file), content).unwrap();
    }

    /// Writes a file of the `.ssh` folder before the app starts.
    pub fn seed_ssh(&self, file: &str, content: &str) {
        let folder = self.folder.0.join("home").join(".ssh");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(file), content).unwrap();
    }

    pub fn saved(&self, file: &str) -> String {
        fs::read_to_string(self.folder.0.join(file)).unwrap_or_default()
    }

    /// Two saved servers, `web` and `db`, the first with a stored password.
    pub fn seed_two_servers(&self) {
        self.seed_server();
        self.seed(
            "servers.json",
            r#"[{"id":"one","name":"web","host":"web.test","port":22,"user":"deploy"},
            {"id":"two","name":"db","host":"db.test","port":22,"user":"admin"}]"#,
        );
    }

    /// Both servers of [`Self::seed_two_servers`] ready to connect: stored passwords and
    /// trusted keys, and a file that only `db` has.
    pub fn seed_two_accounts(&self) {
        self.seed_two_servers();
        let secrets = &self.secrets.0;
        secrets
            .lock()
            .unwrap()
            .insert("two".into(), PASSWORD.into());
        let key = format!(
            r#"{{"key":{{"algorithm":"ssh-ed25519","fingerprint":"{FINGERPRINT}"}},
            "since":1763100000}}"#
        );
        let hosts = format!(r#"{{"hosts":{{"[web.test]:22":{key},"[db.test]:22":{key}}}}}"#);
        self.seed("known_hosts.json", &hosts);
        self.db().add_file("/srv/db.sql");
    }

    /// One saved server with a stored password.
    pub fn seed_server(&self) {
        self.seed(
            "servers.json",
            r#"[{"id":"one","name":"web","host":"web.test","port":22,"user":"deploy"}]"#,
        );
        self.secrets
            .0
            .lock()
            .unwrap()
            .insert("one".into(), PASSWORD.into());
    }

    pub fn seed_known_key(&self, fingerprint: &str) {
        let hosts = format!(
            r#"{{"hosts":{{"[web.test]:22":{{"key":{{"algorithm":"ssh-ed25519",
            "fingerprint":"{fingerprint}"}},"since":1763100000}}}}}}"#
        );
        self.seed("known_hosts.json", &hosts);
    }

    pub fn start<'a>(&self, cx: &'a mut TestAppContext) -> App<'a> {
        let services = Services {
            connector: self.connector.clone(),
            secrets: self.secrets.clone(),
            bin: self.bin.clone(),
            editor: self.editor.clone(),
            watcher: self.watcher.clone(),
            store: Store::new(self.folder.0.clone()),
            filezilla: Some(self.folder.0.join("sitemanager.xml")),
            ssh_config: Some(self.folder.0.join("home").join(".ssh").join("config")),
            user: "kiran".into(),
            home: self.folder.0.join("home"),
            draw_program: env!("CARGO_BIN_EXE_sluice-app").into(),
            system_language: self.windows_speaks,
            updates: UpdateServices {
                releases: self.releases.clone(),
                installer: self.installer.clone(),
                key: self.releases.public_key(),
                pending: self.setup.clone(),
            },
        };
        cx.update(app::init);
        // Inside the same root as the real window, which is what keeps Tab in a dialog.
        let (_, cx) = cx.add_window_view(|window, cx| {
            let shell = cx.new(|cx| Shell::new(services, window, cx));
            Root::new(shell, window, cx)
        });
        let mut app = App { cx };
        app.settle();
        app
    }
}

/// Whether any file below `folder` contains `text`.
pub fn written(folder: &Path, text: &str) -> bool {
    fs::read_dir(folder).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() {
            return written(&path, text);
        }
        String::from_utf8_lossy(&fs::read(path).unwrap()).contains(text)
    })
}

/// Where the icon and name of row `row` of a list are, which carry it.
pub fn name_of(list: &'static str, row: usize) -> gpui_kit::ElementId {
    gpui_kit::ElementId::from((gpui_kit::ElementId::from((list, row)), "name"))
}

/// The running app of a test.
pub struct App<'a> {
    pub cx: &'a mut VisualTestContext,
}

impl App<'_> {
    /// Finishes all pending work and draws the result.
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(TestWindowExt::render_frame);
        self.cx.run_until_parked();
        self.cx.update(TestWindowExt::render_frame);
    }

    /// Gives the window another size, as dragging its border does.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        self.settle();
    }

    /// Lets the delays pass that collect arrivals and redraws.
    pub fn wait(&mut self) {
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.settle();
    }

    pub fn drag(
        &mut self,
        from: impl Into<gpui_kit::ElementId>,
        to: impl Into<gpui_kit::ElementId>,
    ) {
        self.cx.update(|window, cx| window.drag_to(from, to, cx));
        self.settle();
    }

    /// Drags the middle of `from` this far.
    pub fn drag_by(&mut self, from: impl Into<gpui_kit::ElementId>, x: f32, y: f32) {
        let from = from.into();
        self.cx.update(|window, cx| {
            let start = window.find(from).bounds().center();
            window.drag(start, start + point(px(x), px(y)), cx);
        });
        self.settle();
    }

    /// Drags files in from the Explorer and lets them go over `to`.
    pub fn drop_from_explorer(&mut self, paths: &[PathBuf], to: impl Into<gpui_kit::ElementId>) {
        let to = to.into();
        let position = self
            .cx
            .update(|window, _| window.try_find(to).unwrap().bounds().center());
        let paths = ExternalPaths(paths.iter().cloned().collect());
        self.cx
            .simulate_event(FileDropEvent::Entered { position, paths });
        self.settle();
        self.cx.simulate_event(FileDropEvent::Submit { position });
        self.settle();
    }

    /// Replaces what a field holds.
    pub fn retype(&mut self, field: &'static str, text: &str) {
        self.cx
            .update(|window, cx| window.within(field).click("input-state", cx));
        self.settle();
        self.press("ctrl-a");
        self.cx.update(|window, cx| window.input(text, cx));
        self.settle();
    }

    pub fn click(&mut self, id: impl Into<gpui_kit::ElementId>) {
        self.cx.update(|window, cx| window.click(id, cx));
        self.settle();
    }

    pub fn double_click(&mut self, id: impl Into<gpui_kit::ElementId>) {
        self.cx.update(|window, cx| {
            window.click_with_options(id, ClickOptions::new().with_count(2), cx);
        });
        self.settle();
    }

    /// Presses the back button of the mouse over `id`.
    pub fn press_back(&mut self, id: impl Into<gpui_kit::ElementId>) {
        let id = id.into();
        let position = self
            .cx
            .update(|window, _| window.find(id).bounds().center());
        let back = MouseButton::Navigate(NavigationDirection::Back);
        self.cx
            .simulate_mouse_down(position, back, Modifiers::none());
        self.cx.simulate_mouse_up(position, back, Modifiers::none());
        self.settle();
    }

    pub fn press(&mut self, key: &str) {
        self.cx.update(|window, cx| window.press(key, cx));
        self.settle();
    }

    /// Clicks into a field and types.
    pub fn fill(&mut self, field: &'static str, text: &str) {
        self.cx
            .update(|window, cx| window.within(field).click("input-state", cx));
        self.settle();
        self.cx.update(|window, cx| window.input(text, cx));
        self.settle();
    }

    /// Clicks with Ctrl or Shift held.
    pub fn click_with(&mut self, id: impl Into<gpui_kit::ElementId>, modifiers: Modifiers) {
        self.cx
            .update(|window, cx| window.click_with_modifiers(id, modifiers, cx));
        self.settle();
    }

    /// Unfolds "Erweitert" in the server form and brings the end of it into sight.
    pub fn unfold_advanced(&mut self) {
        self.scroll_form_down();
        self.click("advanced");
        self.scroll_form_down();
    }

    /// Brings the end of the server form into sight.
    pub fn scroll_form_down(&mut self) {
        self.scroll_form(-2000.);
    }

    /// Scrolls the server form, down for a negative distance.
    pub fn scroll_form(&mut self, distance: f32) {
        let position = self
            .cx
            .update(|window, _| window.find("server-form").bounds().center());
        self.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(distance))),
            ..ScrollEvent::default()
        });
        self.settle();
    }

    pub fn right_click(&mut self, id: impl Into<gpui_kit::ElementId>) {
        self.cx.update(|window, cx| window.right_click(id, cx));
        self.settle();
    }

    /// Chooses the entry `label` below "Erweitert" in the open menu.
    pub fn choose_advanced(&mut self, label: &str) {
        self.choose("Erweitert");
        let position = self.cx.update(|window, _| {
            let menu = window.within("submenu");
            menu.find_by_label(label).bounds().center()
        });
        self.cx.simulate_click(position, Modifiers::default());
        self.settle();
    }

    /// Chooses the entry `label` of the open menu.
    pub fn choose(&mut self, label: &str) {
        let position = self.cx.update(|window, _| {
            let menu = window.within("popup-menu");
            menu.find_by_label(label).bounds().center()
        });
        self.cx.simulate_click(position, Modifiers::default());
        self.settle();
    }
}

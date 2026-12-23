//! An app with an invented server, its own data folder and passwords in memory.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]
#![allow(clippy::unwrap_used, reason = "a failing helper fails the test")]

pub mod server;

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui_kit::{
    Entity, ExternalPaths, FileDropEvent, Modifiers, TestAppContext, VisualTestContext,
    test::{ClickOptions, TestWindowExt},
};
use secrecy::{ExposeSecret as _, SecretString};
use server::{FakeBin, FakeFiles, FakeServer};
use sluice_app::{
    app,
    secrets::{SecretError, SecretStore},
    services::Services,
    views::Shell,
};
use sluice_core::{HostKey, ServerId, Store};
use sluice_remote::{
    Connector, Pending, RemoteError, RemoteFs,
    ssh::{Credential, Target},
};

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

#[derive(Default)]
pub struct MemorySecrets(pub Mutex<HashMap<String, String>>);

impl MemorySecrets {
    pub fn values(&self) -> Vec<String> {
        self.0.lock().unwrap().values().cloned().collect()
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, id: &ServerId) -> Result<Option<SecretString>, SecretError> {
        let saved = self.0.lock().unwrap().get(&id.0).cloned();
        Ok(saved.map(SecretString::from))
    }

    fn set(&self, id: &ServerId, secret: &SecretString) -> Result<(), SecretError> {
        let value = secret.expose_secret().to_owned();
        self.0.lock().unwrap().insert(id.0.clone(), value);
        Ok(())
    }

    fn delete(&self, id: &ServerId) -> Result<(), SecretError> {
        self.0.lock().unwrap().remove(&id.0);
        Ok(())
    }
}

/// Accepts [`PASSWORD`] and presents [`FINGERPRINT`].
#[derive(Default)]
pub struct FakeConnector {
    pub logins: Mutex<usize>,
    pub server: Arc<FakeServer>,
}

impl Connector for FakeConnector {
    fn host_key(&self, _: String, _: u16) -> Pending<HostKey> {
        Box::pin(async {
            Ok(HostKey {
                algorithm: "ssh-ed25519".into(),
                fingerprint: FINGERPRINT.into(),
            })
        })
    }

    fn connect(&self, _: Target, _: HostKey, credential: Credential) -> Pending<Arc<dyn RemoteFs>> {
        *self.logins.lock().unwrap() += 1;
        let accepted = matches!(
            credential,
            Credential::Password(password) if password.expose_secret() == PASSWORD
        );
        let files = FakeFiles(self.server.clone());
        Box::pin(async move {
            if accepted {
                Ok(Arc::new(files) as Arc<dyn RemoteFs>)
            } else {
                Err(RemoteError::AuthRejected)
            }
        })
    }
}

/// Everything a test needs to know about its app.
pub struct World {
    pub folder: TempFolder,
    pub secrets: Arc<MemorySecrets>,
    pub connector: Arc<FakeConnector>,
    pub bin: Arc<FakeBin>,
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
        }
    }

    pub fn server(&self) -> &FakeServer {
        &self.connector.server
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

    pub fn saved(&self, file: &str) -> String {
        fs::read_to_string(self.folder.0.join(file)).unwrap_or_default()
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
            store: Store::new(self.folder.0.clone()),
            filezilla: Some(self.folder.0.join("sitemanager.xml")),
            home: self.folder.0.join("home"),
        };
        cx.update(app::init);
        let (view, cx) = cx.add_window_view(|window, cx| Shell::new(services, window, cx));
        let mut app = App { view, cx };
        app.settle();
        app
    }
}

/// The running app of a test.
pub struct App<'a> {
    pub view: Entity<Shell>,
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

    pub fn right_click(&mut self, id: impl Into<gpui_kit::ElementId>) {
        self.cx.update(|window, cx| window.right_click(id, cx));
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

    /// Whether a tool is there and can be clicked.
    pub fn offers(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        self.cx.update(|window, _| {
            window
                .try_find(id)
                .is_some_and(|tool| tool.disabled() != Some(true))
        })
    }

    /// Whether the dialog that asks for a secret is open.
    pub fn asks_for_secret(&mut self) -> bool {
        self.has("dialog-confirm")
    }

    pub fn has(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

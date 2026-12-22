//! An app with an invented server, its own data folder and passwords in memory.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]
#![allow(clippy::unwrap_used, reason = "a failing helper fails the test")]

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use gpui_kit::{
    Entity, TestAppContext, VisualTestContext,
    test::{ClickOptions, TestWindowExt},
};
use secrecy::{ExposeSecret as _, SecretString};
use sluice_app::{
    app,
    secrets::{SecretError, SecretStore},
    services::Services,
    views::Shell,
};
use sluice_core::{Entry, EntryKind, HostKey, RemotePath, ServerId, Store};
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

fn entry(name: &str, kind: EntryKind) -> Entry {
    Entry {
        name: name.into(),
        kind,
        size: 100,
        modified: Some(1_790_000_000),
        hidden: name.starts_with('.'),
    }
}

/// `/srv` holds a folder, a file and a hidden file; the folder holds one file.
struct FakeFiles;

impl RemoteFs for FakeFiles {
    fn home(&self) -> Pending<RemotePath> {
        Box::pin(async { Ok(RemotePath::parse("/srv")) })
    }

    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>> {
        Box::pin(async move {
            match folder.as_str() {
                "/srv" => Ok(vec![
                    entry("index.html", EntryKind::File),
                    entry("assets", EntryKind::Folder),
                    entry(".env", EntryKind::File),
                ]),
                "/srv/assets" => Ok(vec![entry("logo.svg", EntryKind::File)]),
                _ => Err(RemoteError::NotFound),
            }
        })
    }
}

/// Accepts [`PASSWORD`] and presents [`FINGERPRINT`].
#[derive(Default)]
pub struct FakeConnector {
    pub logins: Mutex<usize>,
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
        Box::pin(async move {
            if accepted {
                Ok(Arc::new(FakeFiles) as Arc<dyn RemoteFs>)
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
}

impl World {
    pub fn new() -> Self {
        let folder = TempFolder::new();
        fs::create_dir_all(folder.0.join("home")).unwrap();
        Self {
            folder,
            secrets: Arc::default(),
            connector: Arc::default(),
        }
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

    /// Whether the dialog that asks for a secret is open.
    pub fn asks_for_secret(&mut self) -> bool {
        self.has("dialog-confirm")
    }

    pub fn has(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

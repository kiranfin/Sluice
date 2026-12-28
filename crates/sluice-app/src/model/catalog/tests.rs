//! Two running instances on one data folder.

use std::{fs, path::PathBuf};

use gpui_kit::{AppContext as _, Entity, TestAppContext};
use sluice_core::{HostAddress, HostKey, ServerId, ServerProfile, Store, Trust};

use super::*;

/// A folder below the system temp folder, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("sluice-catalog-{}", ServerId::new().0));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// What a Sluice that starts now would read.
    fn open(&self, cx: &mut TestAppContext) -> Entity<Catalog> {
        let store = Store::new(self.0.clone());
        cx.update(|cx| cx.new(|_| Catalog::load(store)))
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn server(name: &str) -> ServerProfile {
    serde_json::from_value(serde_json::json!({
        "id": name, "name": name, "host": name, "port": 22, "user": "u",
    }))
    .unwrap()
}

fn key(fingerprint: &str) -> HostKey {
    HostKey {
        algorithm: "ssh-ed25519".into(),
        fingerprint: fingerprint.into(),
    }
}

#[gpui_kit::test]
fn two_running_instances_keep_what_both_of_them_saved(cx: &mut TestAppContext) {
    let folder = TempFolder::new();
    let (first, second) = (folder.open(cx), folder.open(cx));

    for (catalog, name) in [(&first, "web"), (&second, "db")] {
        catalog.update(cx, |catalog, cx| {
            catalog.save_server(&server(name), cx);
            catalog.trust(&HostAddress::new(name, 22), key(name), 1, cx);
            catalog.change_settings(
                |settings| match name {
                    "web" => settings.show_hidden = true,
                    _ => settings.layout.sidebar_narrow = true,
                },
                cx,
            );
        });
    }

    folder.open(cx).read_with(cx, |catalog, _| {
        let names: Vec<&str> = catalog.servers().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["web", "db"]);
        for name in names {
            assert_eq!(
                catalog.check_key(&HostAddress::new(name, 22), &key(name)),
                Some(Trust::Trusted)
            );
        }
        assert!(catalog.settings().show_hidden);
        assert!(catalog.settings().layout.sidebar_narrow);
    });
}

#[gpui_kit::test]
fn a_server_removed_elsewhere_stays_known_to_who_holds_it(cx: &mut TestAppContext) {
    let folder = TempFolder::new();
    let first = folder.open(cx);
    first.update(cx, |catalog, cx| catalog.save_server(&server("web"), cx));
    let second = folder.open(cx);

    second.update(cx, |catalog, cx| {
        catalog.remove_server(&ServerId("web".into()), cx);
    });
    first.update(cx, Catalog::reload);

    first.read_with(cx, |catalog, _| {
        assert_eq!(catalog.servers(), []);
        assert!(catalog.server(&ServerId("web".into())).is_some());
    });
}

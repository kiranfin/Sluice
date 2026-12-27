//! The data files as earlier versions wrote them. Updating Sluice must not lose or change
//! anything in them.

use std::fs;

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{ServerProfile, Settings, Store, store::tests::TempFolder};

/// Whether everything `old` says is still there in `new`, which may say more.
fn kept(old: &Value, new: &Value, at: &str) {
    match old {
        Value::Object(fields) => {
            for (name, value) in fields {
                let at = format!("{at}.{name}");
                let now = new.get(name).unwrap_or_else(|| panic!("{at} is gone"));
                kept(value, now, &at);
            }
        }
        Value::Array(items) => {
            let now = new.as_array().unwrap_or_else(|| panic!("{at} is no list"));
            assert_eq!(items.len(), now.len(), "{at}");
            for (index, (value, now)) in items.iter().zip(now).enumerate() {
                kept(value, now, &format!("{at}[{index}]"));
            }
        }
        value => assert_eq!(value, new, "{at}"),
    }
}

/// Loads `text` as Sluice does and checks what it would write back.
fn loads_unchanged<T: Serialize + DeserializeOwned + Default>(file: &'static str, text: &str) {
    let folder = TempFolder::new("store-formats");
    fs::write(folder.path().join(file), text).unwrap();
    let store = Store::new(folder.path().to_owned());

    let read: T = store.load(file).unwrap();

    let written = serde_json::to_value(read).unwrap();
    kept(&serde_json::from_str(text).unwrap(), &written, file);
}

#[test]
fn the_settings_of_0_7_1_load_unchanged() {
    let text = include_str!("../testdata/settings-0.7.1.json");
    loads_unchanged::<Settings>("settings.json", text);
}

#[test]
fn the_servers_of_0_7_1_load_unchanged() {
    let text = include_str!("../testdata/servers-0.7.1.json");
    loads_unchanged::<Vec<ServerProfile>>("servers.json", text);
}

#[test]
fn the_settings_of_0_14_1_load_unchanged() {
    let text = include_str!("../testdata/settings-0.14.1.json");
    loads_unchanged::<Settings>("settings.json", text);
}

#[test]
fn the_servers_of_0_14_1_load_unchanged() {
    let text = include_str!("../testdata/servers-0.14.1.json");
    loads_unchanged::<Vec<ServerProfile>>("servers.json", text);
}

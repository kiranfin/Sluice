//! FTPS and FTP next to SFTP: what the form offers and what is asked before the login.

use crate::common::{self, App, PASSWORD, World};
use gpui_kit::TestAppContext;

/// How far FTPS and FTP are below SFTP in the list of protocols.
const FTPS: usize = 1;
const FTP: usize = 2;
/// The third way to log in only exists over SFTP.
const THIRD_LOGIN: (&str, usize) = ("login", 2);

/// Chooses another protocol in the form, with the keyboard.
fn pick(app: &mut App, below: usize) {
    app.click("protocol");
    for _ in 0..below {
        app.press("down");
    }
    app.press("enter");
}

/// Fills the form of the first server and connects to it.
fn connect_new(app: &mut App, protocol: usize, host: &str) {
    pick(app, protocol);
    app.fill("host", host);
    app.fill("user", "deploy");
    app.fill("password", PASSWORD);
    app.click("submit");
}

fn logins(world: &World) -> usize {
    *world.connector.logins.lock().unwrap()
}

#[gpui_kit::test]
fn plain_ftp_is_warned_about_and_has_no_key_file(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    assert!(!app.has("ftp-warning"));
    assert!(app.has(THIRD_LOGIN));

    pick(&mut app, FTP);

    assert!(app.has("ftp-warning"));
    assert!(!app.has(THIRD_LOGIN));
}

#[gpui_kit::test]
fn an_ftp_server_connects_without_a_key_and_without_a_terminal(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    connect_new(&mut app, FTP, "files.test");

    assert!(!app.has("trust"), "there is nothing to check");
    assert!(app.has(("remote-files", 0_usize)));
    let saved: serde_json::Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    assert_eq!(saved[0]["protocol"], "ftp");
    assert_eq!(saved[0]["port"], 21);
    assert_eq!(world.saved("known_hosts.json"), "");
    assert!(!app.has("nav-terminal"));
    assert!(!app.has("dock-terminal"));
}

#[gpui_kit::test]
fn an_unknown_certificate_is_shown_and_remembered(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    connect_new(&mut app, FTPS, "files.test");
    assert!(app.has("trust"));
    assert_eq!(logins(&world), 0, "nothing was sent");

    app.click("trust");

    assert_eq!(logins(&world), 1);
    let known = world.saved("known_hosts.json");
    assert!(known.contains("[files.test]:21") && known.contains("x509"));
}

#[gpui_kit::test]
fn a_certificate_the_system_trusts_connects_without_asking(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    connect_new(&mut app, FTPS, "certified.test");

    assert!(!app.has("trust"));
    assert_eq!(logins(&world), 1);
    let known = world.saved("known_hosts.json");
    assert!(known.contains("certified") && known.contains("[certified.test]:21"));
}

#[gpui_kit::test]
fn a_certificate_that_stops_being_valid_needs_a_tick(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed(
        "servers.json",
        r#"[{"id":"one","name":"web","host":"files.test","port":21,"user":"deploy",
        "protocol":"ftps"}]"#,
    );
    world.seed(
        "known_hosts.json",
        r#"{"hosts":{},"certified":{"[files.test]:21":1763100000}}"#,
    );
    let secrets = &world.secrets.0;
    secrets
        .lock()
        .unwrap()
        .insert("one".into(), PASSWORD.into());
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.click("trust");
    assert_eq!(logins(&world), 0, "nothing was sent");

    app.click("checked-key");
    app.click("trust");

    assert_eq!(logins(&world), 1);
    let saved: serde_json::Value = serde_json::from_str(&world.saved("known_hosts.json")).unwrap();
    assert!(saved["hosts"]["[files.test]:21"].is_object(), "{saved}");
    assert!(saved["certified"]["[files.test]:21"].is_null(), "{saved}");
}

#[gpui_kit::test]
fn a_changed_certificate_stays_blocked_until_it_was_checked(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed(
        "servers.json",
        r#"[{"id":"one","name":"web","protocol":"ftps","host":"web.test","port":21,
        "user":"deploy"}]"#,
    );
    world.seed(
        "known_hosts.json",
        r#"{"hosts":{"[web.test]:21":{"key":{"algorithm":"x509",
        "fingerprint":"AB:CD"},"since":1763100000}}}"#,
    );
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.click("trust");
    assert_eq!(logins(&world), 0, "nothing was sent");

    app.click("checked-key");
    app.click("trust");

    assert_eq!(logins(&world), 1);
    assert!(
        world
            .saved("known_hosts.json")
            .contains(common::FINGERPRINT)
    );
}

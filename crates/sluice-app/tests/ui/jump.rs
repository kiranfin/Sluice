//! A server that is only reached through a jump host.

use std::sync::atomic::Ordering;

use crate::common::{self, App, PASSWORD, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

/// The list shows the servers in the order they were saved.
const DB: (&str, usize) = ("server", 1);
const ROW: (&str, usize) = ("remote-files", 0);

/// A jump host `Büro-Tor` and behind it `Datenbank`, which is reached as `localhost` from
/// there. Both have a stored password, neither a trusted key.
fn world() -> World {
    let world = World::new();
    world.seed(
        "servers.json",
        r#"[{"id":"door","name":"Büro-Tor","host":"door.test","port":22,"user":"kiran"},
        {"id":"db","name":"Datenbank","host":"localhost","port":22,"user":"deploy",
        "jump":"door"}]"#,
    );
    let mut secrets = world.secrets.0.lock().unwrap();
    secrets.insert("door".into(), PASSWORD.into());
    secrets.insert("db".into(), PASSWORD.into());
    drop(secrets);
    world
}

/// The same, with both keys trusted.
fn trusted() -> World {
    let world = world();
    let key = format!(
        r#"{{"key":{{"algorithm":"ssh-ed25519","fingerprint":"{}"}},"since":1763100000}}"#,
        common::FINGERPRINT
    );
    let hosts = format!(
        r#"{{"hosts":{{"[door.test]:22":{key},
        "[localhost]:22 via [door.test]:22":{key}}}}}"#
    );
    world.seed("known_hosts.json", &hosts);
    world
}

fn opening<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(DB);
    app
}

fn label(app: &mut App, id: &'static str) -> String {
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn logins(world: &World) -> (Vec<String>, usize) {
    let entered = world.connector.entered.lock().unwrap().clone();
    (entered, *world.connector.logins.lock().unwrap())
}

#[gpui_kit::test]
fn each_key_is_asked_about_under_its_name_before_anything_is_sent(cx: &mut TestAppContext) {
    let world = world();
    let mut app = opening(&world, cx);

    assert_eq!(
        label(&mut app, "message-heading"),
        "Ist das wirklich Büro-Tor?"
    );
    assert_eq!(
        label(&mut app, "way-note"),
        "Zwischenserver auf dem Weg zu Datenbank"
    );
    assert_eq!(logins(&world), (vec![], 0), "nothing was sent");

    app.click("trust");

    assert_eq!(
        label(&mut app, "message-heading"),
        "Ist das wirklich Datenbank?"
    );
    assert_eq!(label(&mut app, "way-note"), "Erreicht über Büro-Tor");
    assert_eq!(logins(&world), (vec!["kiran@door.test".into()], 0));

    app.click("trust");

    assert!(app.has(ROW));
    assert_eq!(logins(&world).1, 1);
    let known = world.saved("known_hosts.json");
    assert!(known.contains("[door.test]:22"));
    assert!(known.contains("[localhost]:22 via [door.test]:22"));
    assert_eq!(
        label(&mut app, "connection-status"),
        "Verbunden mit localhost über Büro-Tor"
    );
}

#[gpui_kit::test]
fn a_password_is_asked_for_and_saved_for_the_server_it_opens(cx: &mut TestAppContext) {
    let world = trusted();
    world.secrets.0.lock().unwrap().remove("door");
    let mut app = opening(&world, cx);

    assert_eq!(label(&mut app, "dialog-title"), "Passwort für Büro-Tor");
    app.fill("secret", PASSWORD);
    app.press("enter");

    assert!(app.has(ROW));
    let secrets = world.secrets.0.lock().unwrap().clone();
    assert_eq!(secrets.get("door").map(String::as_str), Some(PASSWORD));
    assert_eq!(secrets.len(), 2);
}

#[gpui_kit::test]
fn a_code_of_the_jump_host_is_asked_under_its_name(cx: &mut TestAppContext) {
    let world = trusted();
    *world.connector.jump_code.lock().unwrap() = Some("424242");
    let mut app = opening(&world, cx);

    assert_eq!(label(&mut app, "dialog-title"), "Anmeldung bei Büro-Tor");
    assert!(app.has("way-note"));
    assert_eq!(logins(&world).1, 0, "the server behind waits");
    app.fill("answer-0", "424242");
    app.press("enter");

    assert!(app.has(ROW));
}

#[gpui_kit::test]
fn a_jump_host_without_forwarding_offers_another_try(cx: &mut TestAppContext) {
    let world = trusted();
    world.connector.no_forwarding.store(true, Ordering::Relaxed);
    let mut app = opening(&world, cx);

    assert!(app.has("login-again"));
    assert!(!app.has("edit-server"));
    assert_eq!(logins(&world).1, 0);

    world
        .connector
        .no_forwarding
        .store(false, Ordering::Relaxed);
    app.click("login-again");

    assert!(app.has(ROW));
}

#[gpui_kit::test]
fn removing_a_jump_host_leaves_no_direct_way(cx: &mut TestAppContext) {
    let world = trusted();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.click(("manage-server", 0_usize));
    app.click("remove");
    app.click("dialog-confirm");
    app.press("escape");

    app.click(("server", 0_usize));

    assert!(app.has("edit-server"), "it says what is in the way");
    assert!(!app.has("login-again"));
    assert_eq!(logins(&world), (vec![], 0));
    assert!(world.saved("servers.json").contains(r#""jump": "door""#));
}

#[gpui_kit::test]
fn a_removed_jump_host_opens_the_part_that_names_it(cx: &mut TestAppContext) {
    let world = trusted();
    let mut app = world.start(cx);
    app.click("nav-servers");
    assert!(!app.has("jump"), "folded");
    app.click(("manage-server", 0_usize));
    app.click("remove");
    app.click("dialog-confirm");

    assert!(app.in_form_view("jump"));
}

/// The choice of the way is the first row under "Erweitert", which unfolding leaves at the
/// top of the form.
fn unfold_jump(app: &mut App<'_>) {
    app.scroll_form_down();
    app.click("advanced");
}

#[gpui_kit::test]
fn the_form_offers_a_way_that_makes_no_circle(cx: &mut TestAppContext) {
    let world = trusted();
    let mut app = world.start(cx);
    app.click("nav-servers");

    // The only other server goes through this one, so direct is all there is.
    app.click(("manage-server", 0_usize));
    unfold_jump(&mut app);
    app.click("jump");
    app.press("down");
    app.press("enter");
    assert!(!app.has("save"), "nothing has changed");

    app.click(("manage-server", 1_usize));
    app.click("jump");
    app.press("up");
    app.press("enter");
    app.click("save");

    let saved: serde_json::Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    assert_eq!(saved[1]["jump"], serde_json::Value::Null);
    let password = world.secrets.0.lock().unwrap().get("db").cloned();
    assert_eq!(password, None, "another way may be another machine");
}

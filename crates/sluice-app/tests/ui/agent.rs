//! Logging in with a key that an SSH agent holds.

use crate::common::{self, App, World, fakes::ACCEPTED_KEY};
use gpui_kit::TestAppContext;
use sluice_core::AgentKey;

const ROW: (&str, usize) = ("remote-files", 0);
/// The third way to log in.
const BY_AGENT: (&str, usize) = ("login", 2);

fn key(fingerprint: &str, comment: &str) -> AgentKey {
    AgentKey {
        fingerprint: fingerprint.into(),
        comment: comment.into(),
    }
}

/// An agent with the key the server takes and one it does not.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    let keys = vec![key(ACCEPTED_KEY, "laptop"), key("SHA256:other", "old")];
    *world.connector.agent.lock().unwrap() = Some(keys);
    world
}

/// Lets the saved server log in with the agent, and with `fingerprint` only, if given.
fn saved_with(world: &World, fingerprint: Option<&str>) {
    let mut servers: serde_json::Value =
        serde_json::from_str(&world.saved("servers.json")).unwrap();
    let chosen = fingerprint.map(|fingerprint| key(fingerprint, "YubiKey"));
    servers[0]["login"] = serde_json::json!({ "method": "agent", "key": chosen });
    world.seed("servers.json", &servers.to_string());
}

fn saved_login(world: &World) -> serde_json::Value {
    let servers: serde_json::Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["login"].clone()
}

fn connecting<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn the_form_saves_a_chosen_key_and_no_password(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click("nav-servers");

    app.click(BY_AGENT);
    assert!(app.has("agent-key") && app.has("agent-note"));
    app.click("agent-key");
    app.press("down");
    app.press("enter");
    app.click("save");

    let login = saved_login(&world);
    assert_eq!(login["method"], "agent");
    assert_eq!(login["key"]["fingerprint"], ACCEPTED_KEY);
    assert_eq!(login["key"]["comment"], "laptop");
    let none: [String; 0] = [];
    assert_eq!(world.secrets.values(), none, "the password is not needed");
}

#[gpui_kit::test]
fn a_login_with_the_agent_asks_for_nothing(cx: &mut TestAppContext) {
    let world = world();
    saved_with(&world, None);
    world.secrets.0.lock().unwrap().clear();

    let mut app = connecting(&world, cx);

    assert!(app.has(ROW));
    assert!(!app.has("secret"));
    assert_eq!(world.secrets.values(), [] as [String; 0]);
}

#[gpui_kit::test]
fn a_missing_key_stays_chosen_and_the_server_can_be_edited(cx: &mut TestAppContext) {
    let world = world();
    saved_with(&world, Some("SHA256:elsewhere"));
    let mut app = connecting(&world, cx);
    assert!(!app.has(ROW));
    assert!(app.has("login-again"));

    app.click("edit-server");
    assert!(app.has("agent-key"));
    app.fill("name", " (neu)");
    app.click("save");

    let login = saved_login(&world);
    assert_eq!(login["key"]["fingerprint"], "SHA256:elsewhere");
}

#[gpui_kit::test]
fn without_an_agent_it_says_so_and_tries_again(cx: &mut TestAppContext) {
    let world = world();
    saved_with(&world, None);
    let keys = world.connector.agent.lock().unwrap().take();
    let mut app = connecting(&world, cx);
    assert!(app.has("login-again"));
    assert!(!app.has("edit-server"), "no other key would help");

    *world.connector.agent.lock().unwrap() = keys;
    app.click("login-again");

    assert!(app.has(ROW));
}

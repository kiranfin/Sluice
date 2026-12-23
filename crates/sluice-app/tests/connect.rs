//! The way to a server, clicked through in a headless window.

mod common;

use common::{PASSWORD, World};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn a_new_server_is_saved_checked_and_opened(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.fill("host", "web.test");
    app.fill("user", "deploy");
    app.fill("password", PASSWORD);
    app.click("submit");
    assert!(app.has("trust"), "an unknown key is shown first");
    assert_eq!(*world.connector.logins.lock().unwrap(), 0);

    app.click("trust");

    assert!(app.has(("remote-files", 0_usize)));
    assert!(world.saved("servers.json").contains("web.test"));
    assert!(
        world
            .saved("known_hosts.json")
            .contains(common::FINGERPRINT)
    );
    assert!(!world.saved("servers.json").contains(PASSWORD));
    assert_eq!(world.secrets.values(), [PASSWORD]);
}

#[gpui_kit::test]
fn a_changed_key_stays_blocked_until_it_was_checked(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key("SHA256:the-old-one");
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.click("trust");
    assert_eq!(
        *world.connector.logins.lock().unwrap(),
        0,
        "nothing was sent"
    );
    assert!(world.saved("known_hosts.json").contains("the-old-one"));

    app.click("checked-key");
    app.click("trust");
    assert_eq!(*world.connector.logins.lock().unwrap(), 1);
    assert!(
        world
            .saved("known_hosts.json")
            .contains(common::FINGERPRINT)
    );
}

#[gpui_kit::test]
fn staying_disconnected_sends_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key("SHA256:the-old-one");
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.click("leave");

    assert!(app.has("connect-again"));
    assert_eq!(*world.connector.logins.lock().unwrap(), 0);
}

#[gpui_kit::test]
fn a_wrong_password_is_asked_again_and_saved_when_it_works(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world
        .secrets
        .0
        .lock()
        .unwrap()
        .insert("one".into(), "old".into());
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    assert!(app.asks_for_secret());
    app.fill("secret", PASSWORD);
    app.press("enter");

    assert!(app.has(("remote-files", 0_usize)));
    assert_eq!(world.secrets.values(), [PASSWORD]);
}

#[gpui_kit::test]
fn escape_closes_the_password_question(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.secrets.0.lock().unwrap().clear();
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.press("escape");

    assert!(!app.asks_for_secret());
    assert!(app.has("connect-again"));
}

#[gpui_kit::test]
fn escape_on_an_unknown_key_trusts_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    assert!(app.has("trust"));
    app.press("escape");

    assert!(!app.has("trust"));
    assert!(app.has("connect-again"));
    assert_eq!(world.saved("known_hosts.json"), "");
    assert_eq!(*world.connector.logins.lock().unwrap(), 0);
}

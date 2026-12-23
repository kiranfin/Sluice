//! Several connections side by side.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use std::{fs, sync::atomic::Ordering};

use common::{App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt};

const WEB: (&str, usize) = ("nav-server", 0);
const DB: (&str, usize) = ("nav-server", 1);
const FIRST: (&str, usize) = ("tab", 0);
const SECOND: (&str, usize) = ("tab", 1);
/// Rows of the server column of `web`: the folder `assets`, then `index.html`. `db` has
/// `db.sql` between them.
const WEB_ENTRIES: usize = 2;
const DB_ENTRIES: usize = 3;

/// Two servers ready to connect, and one file on this PC.
fn world() -> World {
    let world = World::new();
    world.seed_two_accounts();
    fs::write(world.folder.0.join("home").join("a.txt"), "local").unwrap();
    world
}

/// `web` in the first tab and `db` in the second, which is on screen.
fn both<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app.click(DB);
    app
}

#[gpui_kit::test]
fn every_tab_keeps_its_own_folders_and_selection(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);
    app.double_click(("remote-files", 0_usize));
    app.click(("local-files", 0_usize));

    app.click(DB);
    assert_eq!(app.count("remote-files"), DB_ENTRIES);
    assert!(!app.offers("rename"), "nothing is selected here");

    app.click(FIRST);
    assert_eq!(app.count("remote-files"), 1, "still inside assets");
    assert!(app.offers("rename"), "still selected");
}

#[gpui_kit::test]
fn the_same_file_goes_to_both_servers(cx: &mut TestAppContext) {
    let world = world();
    world.server().held.store(true, Ordering::Relaxed);
    world.db().held.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    app.click(WEB);
    app.click(("local-files", 0_usize));
    app.click("upload");
    app.click(DB);
    app.click(("local-files", 0_usize));
    app.click("upload");
    world.server().release();
    world.db().release();
    app.wait();

    assert_eq!(world.server().size("/srv/a.txt"), Some(5));
    assert_eq!(world.db().size("/srv/a.txt"), Some(5));
}

#[gpui_kit::test]
fn closing_a_tab_that_transfers_asks_first(cx: &mut TestAppContext) {
    let world = world();
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = both(&world, cx);
    app.click(FIRST);
    app.click(("local-files", 0_usize));
    app.click("upload");

    app.press("ctrl-w");
    app.click("dialog-cancel");
    assert_eq!(app.count("tab"), 2);

    app.press("ctrl-w");
    app.click("dialog-confirm");
    world.server().release();
    app.wait();

    assert_eq!(app.count("tab"), 1);
    assert_eq!(world.server().size("/srv/a.txt"), None, "cancelled");
}

#[gpui_kit::test]
fn a_second_tab_of_a_server_closes_without_a_question(cx: &mut TestAppContext) {
    let world = world();
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click(WEB);
    app.click(("local-files", 0_usize));
    app.click("upload");

    app.right_click(FIRST);
    app.choose("Tab duplizieren");
    assert_eq!(app.count("tab"), 2);
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
    app.press("ctrl-w");
    world.server().release();
    app.wait();

    assert_eq!(app.count("tab"), 1);
    assert_eq!(world.server().size("/srv/a.txt"), Some(5), "goes on");
}

#[gpui_kit::test]
fn a_password_question_in_the_back_waits_for_its_tab(cx: &mut TestAppContext) {
    let world = world();
    world.secrets.0.lock().unwrap().remove("two");
    world.db().slow_login.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click(WEB);
    // Without a stored password db asks for one, and here only after the tab was left.
    app.click(DB);
    app.fill("secret", "wrong");
    app.press("enter");
    app.press("ctrl-tab");
    app.click(("local-files", 0_usize));

    world.db().release();
    app.settle();
    assert!(!app.asks_for_secret(), "the question stays with its tab");
    app.press("f2");
    assert!(app.has("dialog-confirm"), "f2 still reaches the files");
    app.press("escape");

    app.press("ctrl-tab");
    assert!(app.asks_for_secret());
    // The field has the keyboard without a click.
    world.db().slow_login.store(false, Ordering::Relaxed);
    app.cx
        .update(|window, cx| window.input(common::PASSWORD, cx));
    app.settle();
    app.press("enter");

    assert!(!app.asks_for_secret());
    assert_eq!(app.count("remote-files"), DB_ENTRIES);
}

#[gpui_kit::test]
fn writing_directly_is_asked_for_one_server_at_a_time(cx: &mut TestAppContext) {
    let world = world();
    for server in [world.server(), world.db()] {
        server.direct_only.store(true, Ordering::Relaxed);
        server.held.store(true, Ordering::Relaxed);
    }
    let mut app = world.start(cx);
    for server in [WEB, DB] {
        app.click(server);
        app.click(("local-files", 0_usize));
        app.click("upload");
    }
    world.server().release();
    world.db().release();
    app.wait();

    app.click("dialog-confirm");
    app.wait();
    assert_eq!(world.server().size("/srv/a.txt"), Some(5));
    assert_eq!(world.db().size("/srv/a.txt"), None, "not asked yet");

    app.click("dialog-cancel");
    app.wait();
    assert_eq!(world.db().size("/srv/a.txt"), None);
}

#[gpui_kit::test]
fn the_tabs_come_back_without_connecting(cx: &mut TestAppContext) {
    let world = world();
    let saved = r#"{"servers":["two",null,"gone","one"],"front":3}"#;
    world.seed("tabs.json", saved);

    let mut app = world.start(cx);

    assert_eq!(app.count("tab"), 3, "without the removed server");
    assert!(app.has("connect-again"));
    assert_eq!(*world.connector.logins.lock().unwrap(), 0);
    assert!(world.saved("tabs.json").contains(r#""front": 2"#));
    app.click(SECOND);
    assert!(app.has(("server", 0_usize)));
}

#[gpui_kit::test]
fn a_damaged_tab_file_is_left_alone(cx: &mut TestAppContext) {
    let world = world();
    world.seed("tabs.json", "{oops");

    let mut app = world.start(cx);
    app.click(WEB);

    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
    assert_eq!(world.saved("tabs.json"), "{oops");
}

#[gpui_kit::test]
fn removing_a_server_closes_its_tabs(cx: &mut TestAppContext) {
    let world = world();
    let mut app = both(&world, cx);
    assert_eq!(app.count("tab"), 2);

    app.click("nav-servers");
    app.click("remove");
    app.click("dialog-confirm");
    app.click("close-manager");

    assert_eq!(app.count("tab"), 1);
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
}

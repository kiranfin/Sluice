//! The search of Ctrl+K: files of the folders on screen, servers and commands.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use common::{App, World};
use gpui_kit::{TestAppContext, px, size, test::TestWindowExt as _};

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("alpha.txt", "a");
    world.write_local("note.txt", "note");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn search(app: &mut App<'_>, text: &str) {
    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

#[gpui_kit::test]
fn a_found_file_is_selected_and_the_keys_apply_to_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    search(&mut app, "note");
    app.press("enter");
    assert!(!app.has("search-close"));
    app.press("ctrl-u");
    app.wait();

    assert_eq!(world.server().size("/srv/note.txt"), Some(4));
    assert_eq!(world.server().size("/srv/alpha.txt"), None);
}

#[gpui_kit::test]
fn the_arrows_choose_among_the_hits(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    // Both local files end like that; the second one is meant.
    search(&mut app, ".txt");
    assert_eq!(app.count("hit"), 2);
    app.press("down");
    app.press("down");
    app.press("enter");
    app.press("ctrl-u");
    app.wait();

    assert_eq!(world.server().size("/srv/note.txt"), Some(4));
    assert_eq!(world.server().size("/srv/alpha.txt"), None);
}

#[gpui_kit::test]
fn deleting_from_the_search_still_asks_first(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click(("local-files", 0_usize));

    search(&mut app, "löschen");
    app.press("enter");

    assert!(
        app.has("dialog-confirm"),
        "the Enter of the search confirms nothing"
    );
    assert!(world.bin.0.lock().unwrap().is_empty());
}

#[gpui_kit::test]
fn a_command_is_done_from_the_search(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    search(&mut app, "einstell");
    app.press("enter");

    assert!(app.has("settings-close"));
}

#[gpui_kit::test]
fn a_server_is_found_and_connected(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_two_accounts();
    let mut app = world.start(cx);

    search(&mut app, "db");
    app.press("enter");
    app.wait();

    assert!(app.has(("remote-files", 0_usize)));
    assert!(world.saved("tabs.json").contains("two"));
}

#[gpui_kit::test]
fn escape_closes_only_the_search_and_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click(("local-files", 0_usize));

    search(&mut app, "no such thing anywhere");
    assert_eq!(app.count("hit"), 0);
    app.press("enter");
    assert!(app.has("search-close"), "there is nothing to do");
    app.press("escape");
    assert!(!app.has("search-close"));
    app.press("delete");

    assert!(app.has("dialog-confirm"), "the list has the keyboard again");
}

#[gpui_kit::test]
fn the_toolbar_and_a_click_on_a_hit_work_too(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("nav-search");
    app.cx.update(|window, cx| window.input("tastenk", cx));
    app.settle();
    assert_eq!(
        app.count("hit"),
        0,
        "a page of the settings is not a command"
    );
    app.press("ctrl-a");
    app.cx.update(|window, cx| window.input("neuer tab", cx));
    app.settle();
    app.click(("hit", 0_usize));

    assert!(!app.has("search-close"));
    assert!(app.has(("tab", 1_usize)));
}

#[gpui_kit::test]
fn the_search_fits_beside_the_tools(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    for width in [1100., 1920.] {
        app.cx.simulate_resize(size(px(width), px(900.)));
        app.settle();

        assert!(app.room_right_of("nav-search") >= px(12.), "{width}");
        assert!(app.width("nav-search") >= px(140.), "{width}");
    }
}

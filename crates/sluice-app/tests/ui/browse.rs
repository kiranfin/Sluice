//! Moving through folders.

use std::sync::atomic::Ordering;

use crate::common::{self, App, World};
use gpui_kit::{Modifiers, TestAppContext};

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn folders_come_first_and_hidden_files_on_request(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    assert!(app.has(("remote-files", 1_usize)));
    assert!(!app.has(("remote-files", 2_usize)), ".env is hidden");

    app.click("menu-view");
    app.choose("Versteckte Dateien");

    assert!(app.has(("remote-files", 2_usize)));
    assert!(world.saved("settings.json").contains("true"));
}

#[gpui_kit::test]
fn a_double_click_opens_a_folder_and_backspace_leaves_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.double_click(("remote-files", 0_usize));
    assert!(!app.has(("remote-files", 1_usize)), "assets holds one file");

    app.press("backspace");
    assert!(app.has(("remote-files", 1_usize)));
}

#[gpui_kit::test]
fn the_back_button_of_the_mouse_leaves_the_folder_under_the_pointer(cx: &mut TestAppContext) {
    let world = World::new();
    std::fs::create_dir_all(world.folder.0.join("home/projects")).unwrap();
    let mut app = connected(&world, cx);
    app.double_click(("local-files", 0_usize));
    app.double_click(("remote-files", 0_usize));
    assert!(!app.has(("local-files", 0_usize)), "projects is empty");

    app.press_back("remote-up");
    assert!(app.has(("remote-files", 1_usize)), "the server is one up");
    assert!(!app.has(("local-files", 0_usize)), "this PC stayed");

    app.press_back("local-up");
    assert!(app.has(("local-files", 0_usize)));
}

#[gpui_kit::test]
fn the_local_side_shows_this_pc(cx: &mut TestAppContext) {
    let world = World::new();
    std::fs::create_dir_all(world.folder.0.join("home/projects")).unwrap();
    let mut app = connected(&world, cx);

    assert!(app.has(("local-files", 0_usize)));
}

#[gpui_kit::test]
fn a_long_folder_only_builds_the_rows_on_screen(cx: &mut TestAppContext) {
    let world = World::new();
    let home = world.folder.0.join("home");
    std::fs::create_dir_all(&home).unwrap();
    for number in 0..300 {
        std::fs::write(home.join(format!("file-{number:03}")), "").unwrap();
    }
    let mut app = connected(&world, cx);

    assert!(app.has(("local-files", 0_usize)));
    assert!(!app.has(("local-files", 250_usize)));
}

fn with_three_files(world: &World) {
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(world.folder.0.join("home").join(name), "").unwrap();
    }
}

#[gpui_kit::test]
fn clicks_select_as_in_the_explorer(cx: &mut TestAppContext) {
    let world = World::new();
    with_three_files(&world);
    let mut app = connected(&world, cx);

    app.click(("local-files", 0_usize));
    app.click(("local-files", 1_usize));
    assert!(app.offers("rename"), "a plain click selects one file");

    app.click_with(("local-files", 2_usize), Modifiers::shift());
    assert!(!app.offers("rename") && app.offers("delete"));

    app.press("escape");
    assert!(!app.offers("delete"), "escape selects nothing");
}

#[gpui_kit::test]
fn the_keyboard_moves_through_the_list(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click(("remote-files", 1_usize));
    app.press("up");
    app.press("enter");
    assert!(!app.has(("remote-files", 1_usize)), "assets is open");

    app.press("ctrl-a");
    assert!(app.offers("download"));
}

#[gpui_kit::test]
fn a_list_that_lost_the_connection_connects_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    let logins = *world.connector.logins.lock().unwrap();
    app.click(("remote-files", 1_usize));
    world.server().lists_fail.store(true, Ordering::Relaxed);
    app.press("f5");
    assert!(!app.has(("remote-files", 1_usize)), "the list failed");

    // The button below the message logs in anew instead of only reading the folder again.
    world.server().lists_fail.store(false, Ordering::Relaxed);
    app.click(("remote-files", 0_usize));

    assert_eq!(*world.connector.logins.lock().unwrap(), logins + 1);
    assert!(app.has(("remote-files", 1_usize)));
}

#[gpui_kit::test]
fn a_menu_opens_switches_and_closes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("menu-file");
    assert!(app.has("popup-menu"));
    app.click("menu-file");
    assert!(!app.has("popup-menu"), "the second click closes it");

    app.click("menu-edit");
    app.press("escape");
    assert!(!app.has("popup-menu"));
}

#[gpui_kit::test]
fn the_menu_disconnects(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("menu-server");
    app.choose("Verbindung trennen");

    assert!(app.has("connect-again"), "the server stays chosen");
    assert!(!app.has(("remote-files", 0_usize)));

    app.click("connect-again");
    assert!(app.has(("remote-files", 0_usize)));
}

#[gpui_kit::test]
fn this_pc_is_listed_before_any_connection(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    std::fs::create_dir_all(world.folder.0.join("home/projects")).unwrap();
    let mut app = world.start(cx);

    assert!(app.has(("local-files", 0_usize)));
    assert!(app.has(("server", 0_usize)), "the server side offers it");
    assert!(!app.has("submit"), "no dialog opens by itself");
}

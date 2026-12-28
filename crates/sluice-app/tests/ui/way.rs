//! Back and forward through the folders a side has shown.

use std::fs;

use crate::{
    common::{self, App, World},
    helpers::{chosen, names},
};
use gpui_kit::TestAppContext;

const SITE: [&str; 2] = ["assets", "a.txt"];

/// A linked pair whose local folder holds `assets` with `logo.txt`, and `a.txt`.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("a.txt", "a");
    fs::create_dir_all(world.site().join("assets")).unwrap();
    world.write_local("assets/logo.txt", "x");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn the_keys_and_the_mouse_go_back_and_forward_to_the_old_place(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.double_click(("local-files", 0_usize));
    assert_eq!(names(&mut app, "local-files"), ["logo.txt"]);

    app.press_back(("local-files", 0_usize));

    assert_eq!(names(&mut app, "local-files"), SITE);
    assert_eq!(chosen(&world, &mut app), ["assets"]);
    app.press("alt-right");
    assert_eq!(names(&mut app, "local-files"), ["logo.txt"]);
    app.press("alt-left");
    assert_eq!(names(&mut app, "local-files"), SITE);
}

#[gpui_kit::test]
fn without_a_way_back_goes_up_and_forward_comes_down_again(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    // This side has not been anywhere else yet.
    app.press_back(("local-files", 0_usize));
    assert!(names(&mut app, "local-files").contains(&"site".to_owned()));

    app.press("alt-right");

    assert_eq!(names(&mut app, "local-files"), SITE);
}

#[gpui_kit::test]
fn a_folder_that_is_gone_is_said_and_leaves_the_way(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.double_click(("local-files", 0_usize));
    app.press("backspace");
    fs::remove_dir_all(world.site().join("assets")).unwrap();
    app.press("f5");

    app.press("alt-left");

    assert!(app.has("dialog-title"), "the folder is gone");
    app.click("dialog-confirm");
    assert_eq!(names(&mut app, "local-files"), ["a.txt"]);
    // The way has nothing left but to go up.
    app.press("alt-left");
    assert!(names(&mut app, "local-files").contains(&"site".to_owned()));
}

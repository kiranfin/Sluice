//! Typing a path, a new name or a new folder right in the file list.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use common::{App, World};
use gpui_kit::TestAppContext;

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    let mut app = world.start(cx);
    // The list of servers is in the right column, which is the active one afterwards.
    app.click(("server", 0_usize));
    app
}

/// Makes this PC the column that keys apply to.
fn on_this_pc(app: &mut App<'_>) {
    app.click(("local-sort", 0_usize));
}

#[gpui_kit::test]
fn a_typed_path_is_opened_with_enter(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("remote-path-edit");
    app.retype("remote-path", "/srv/assets");
    app.press("enter");

    assert!(!app.has("remote-path"), "the steps are back");
    assert!(!app.has(("remote-files", 1_usize)), "assets holds one file");
}

#[gpui_kit::test]
fn a_folder_that_is_not_there_leaves_the_list_and_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("remote-path-edit");
    app.retype("remote-path", "/srv/nowhere");
    app.press("enter");

    assert!(app.has("dialog-confirm"), "a notice");
    assert!(!app.has("dialog-cancel"), "nothing to decline");
    app.click("dialog-confirm");
    assert!(app.has(("remote-files", 1_usize)), "still in /srv");
}

#[gpui_kit::test]
fn escape_gives_up_a_typed_path(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.press("ctrl-l");
    assert!(
        app.has("remote-path"),
        "Ctrl+L types into the active column"
    );
    app.press("escape");

    assert!(!app.has("remote-path"));
}

#[gpui_kit::test]
fn a_new_folder_given_up_is_not_created(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    on_this_pc(&mut app);

    app.press("ctrl-shift-n");
    assert!(app.has("row-name"));
    app.press("escape");
    app.wait();

    assert!(!app.has("row-name"));
    assert!(!world.folder.0.join("home/Neuer Ordner").exists());
}

#[gpui_kit::test]
fn a_new_folder_is_named_even_in_an_empty_folder(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    assert!(
        !app.has(("local-files", 0_usize)),
        "the home folder is empty"
    );
    on_this_pc(&mut app);

    app.press("ctrl-shift-n");
    app.retype("row-name", "web");
    app.press("enter");
    app.wait();

    assert!(world.folder.0.join("home/web").is_dir());
}

#[gpui_kit::test]
fn clicking_elsewhere_gives_up_a_new_name(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    // Only the window in front reports that the keyboard moved away from a field.
    app.cx.update(|window, _| window.activate_window());
    app.settle();
    app.click(("remote-files", 1_usize));
    app.press("f2");

    app.click("row-name");
    assert!(app.has("row-name"), "a click into the field stays in it");
    app.retype("row-name", "start.html");
    app.click(("local-sort", 0_usize));

    assert!(!app.has("row-name"));
    assert!(world.server().node("/srv/index.html").is_some());
}

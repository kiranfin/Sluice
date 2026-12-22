//! Moving through folders.

mod common;

use common::{App, World};
use gpui_kit::TestAppContext;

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

    app.click("show-hidden");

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

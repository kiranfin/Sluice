//! Quitting while something would be lost with it.

use std::{fs, sync::atomic::Ordering, time::Duration};

use crate::common::{self, App, World};
use gpui_kit::TestAppContext;

const WEB: (&str, usize) = ("server", 0);
/// Row of `notes.txt` in the server column, after the folder and `index.html`.
const NOTES: usize = 2;

/// `web` with a linked folder, a file to upload and one to edit.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().add_file("/srv/notes.txt");
    fs::write(world.site().join("a.txt"), "local").unwrap();
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

/// Starts an upload that does not end before the server releases it.
fn uploading<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = connected(world, cx);
    app.click(("local-files", 0_usize));
    app.click("upload");
    app
}

/// What the close button of the window does. True if the window may go.
fn close_window(app: &mut App) -> bool {
    let may = app.cx.simulate_close();
    app.settle();
    may
}

#[gpui_kit::test]
fn quitting_with_nothing_under_way_needs_no_question(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    assert!(close_window(&mut app));
}

#[gpui_kit::test]
fn quitting_while_transferring_asks_and_cancels(cx: &mut TestAppContext) {
    let world = world();
    let mut app = uploading(&world, cx);

    assert!(!close_window(&mut app));
    app.click("dialog-cancel");
    assert!(!close_window(&mut app), "asked again");
    app.click("dialog-confirm");
    assert!(!close_window(&mut app), "still clearing up");
    world.server().release();
    app.wait();

    assert_eq!(world.server().size("/srv/a.txt"), None, "cancelled");
    assert!(close_window(&mut app));
}

#[gpui_kit::test]
fn quitting_does_not_wait_forever_for_a_server(cx: &mut TestAppContext) {
    let world = world();
    let mut app = uploading(&world, cx);

    assert!(!close_window(&mut app));
    app.click("dialog-confirm");
    app.cx.executor().advance_clock(Duration::from_secs(6));
    app.settle();

    assert!(close_window(&mut app));
}

#[gpui_kit::test]
fn the_quit_entry_asks_too(cx: &mut TestAppContext) {
    let world = world();
    let mut app = uploading(&world, cx);

    app.click("menu-file");
    app.choose("Beenden");

    assert!(app.has("dialog-confirm"));
}

#[gpui_kit::test]
fn quitting_with_a_save_that_is_not_sent_yet_asks(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    let mut app = connected(&world, cx);
    app.click(("remote-files", NOTES));
    app.press("f4");
    let copy = world.editor.0.lock().unwrap().last().unwrap().0.clone();
    // Not looked at yet.
    fs::write(copy, "last words").unwrap();

    assert!(!close_window(&mut app));
    assert!(app.has("dialog-confirm"));
}

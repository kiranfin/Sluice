//! The list of transfers: failing, stopping and asking.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use std::sync::atomic::Ordering;

use common::{App, World};
use gpui_kit::TestAppContext;

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("new.txt", "new");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn a_failed_transfer_stays_listed_and_can_be_repeated(cx: &mut TestAppContext) {
    let world = World::new();
    world
        .server()
        .refused
        .lock()
        .unwrap()
        .insert("new.txt".into());
    let mut app = connected(&world, cx);

    app.click("upload-all");
    assert!(app.has(("retry-transfer", 1_usize)));

    world.server().refused.lock().unwrap().clear();
    app.click(("retry-transfer", 1_usize));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
    assert!(!app.has(("retry-transfer", 1_usize)));
}

#[gpui_kit::test]
fn a_running_transfer_can_be_stopped(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);
    app.click("upload-all");
    assert!(
        !app.offers("upload-all"),
        "what is under way is not offered again"
    );

    app.click(("cancel-transfer", 1_usize));
    world.server().release();
    app.wait();

    assert!(world.server().node("/srv/new.txt").is_none());
    assert!(app.offers("upload-all"), "it is still only here");
}

#[gpui_kit::test]
fn writing_without_a_temporary_file_needs_a_yes(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().direct_only.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);

    app.click("upload-all");
    assert!(world.server().node("/srv/new.txt").is_none());
    app.click("dialog-confirm");

    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

#[gpui_kit::test]
fn a_closed_list_stays_closed_unless_something_fails(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click("upload-all");
    assert!(app.has("clear-finished"), "new transfers open the list");
    app.click("close-queue");

    app.click(("local-files", 0_usize));
    app.click("upload");
    assert!(!app.has("clear-finished"));

    world
        .server()
        .refused
        .lock()
        .unwrap()
        .insert("new.txt".into());
    app.click(("local-files", 0_usize));
    app.click("upload");
    assert!(app.has("clear-finished"), "a failure has to be seen");
}

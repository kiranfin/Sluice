//! Showing what differs between the two versions of a file.

use std::sync::atomic::Ordering;

use crate::common::{self, App, World};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};

/// `index.html` in the server column, after the folder, and in the comparison.
const INDEX: usize = 1;
const MENU: &str = "Unterschiede zeigen";

/// A linked pair whose `index.html` differs.
fn world(server: &[u8], local: &str) -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().write("/srv/index.html", server);
    world.write_local("index.html", local);
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// Asks for the differences of `index.html` in the menu of the server column.
fn shown<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = connected(world, cx);
    app.right_click(("remote-files", INDEX));
    app.choose(MENU);
    app.wait();
    app
}

/// The folders server files are fetched into.
fn fetched(world: &World) -> usize {
    std::fs::read_dir(world.folder.0.join("edits")).map_or(0, Iterator::count)
}

/// The line of the comparison that stands for `index.html`, and whether it is ticked.
fn compared_line(app: &mut App<'_>) -> (usize, bool) {
    let lines = app.count("compare-row");
    app.cx.update(|window, _| {
        let found = (0..lines).find_map(|line| {
            let row = window.find(("compare-row", line));
            let index = row.label()?.contains("index.html");
            index.then(|| (line, row.checked() == Some(true)))
        });
        found.unwrap()
    })
}

#[gpui_kit::test]
fn the_menu_of_a_changed_file_shows_both_versions(cx: &mut TestAppContext) {
    let world = world(b"one\ntwo\n", "one\nthree\n");
    let mut app = shown(&world, cx);

    assert!(app.has("diff-text"));
    assert!(app.has("diff-next") && app.has("diff-whole"));
    assert_eq!(fetched(&world), 0, "the server file is gone again");

    app.click("diff-whole");
    app.click(("diff-mode", 1_usize));
    app.press("f3");
    app.press("escape");

    assert!(!app.has("diff-close"));
}

#[gpui_kit::test]
fn the_keyboard_goes_back_to_the_file_list(cx: &mut TestAppContext) {
    let world = world(b"one\n", "two\n");
    let mut app = shown(&world, cx);

    app.click("diff-close");
    app.press("f4");

    assert!(app.has("editor-save"), "F4 reached the selected file");
}

#[gpui_kit::test]
fn a_file_over_a_megabyte_is_not_fetched(cx: &mut TestAppContext) {
    let world = world(&vec![b'a'; 1024 * 1024 + 1], "small\n");
    let app = &mut shown(&world, cx);

    assert!(app.has("diff-too-large"));
    assert!(!app.has("diff-text"));
    assert_eq!(world.server().copies.load(Ordering::Relaxed), 0);
}

#[gpui_kit::test]
fn a_file_that_is_no_text_has_no_lines(cx: &mut TestAppContext) {
    let world = world(b"\x89PNG\0\0\x01", "text\n");
    let mut app = shown(&world, cx);

    assert!(app.has("diff-not-text"));
    assert!(!app.has(("diff-mode", 0_usize)));
}

#[gpui_kit::test]
fn other_line_ends_are_said_instead_of_shown(cx: &mut TestAppContext) {
    let world = world(b"one\r\ntwo\r\n", "one\ntwo\n");
    let mut app = shown(&world, cx);

    assert!(app.has("diff-stored"));
    assert!(!app.has("diff-text"));
}

#[gpui_kit::test]
fn a_file_the_server_refuses_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world(b"one\n", "two\n");
    let refused = &world.server().refused;
    refused.lock().unwrap().insert("index.html".into());
    let mut app = shown(&world, cx);
    assert!(app.has("diff-retry"));

    refused.lock().unwrap().clear();
    app.click("diff-retry");
    app.wait();

    assert!(app.has("diff-text"));
    app.press("escape");
    assert!(!app.has("diff-close"), "the keyboard stayed in the view");
}

#[gpui_kit::test]
fn a_lost_connection_leaves_no_fetched_file_behind(cx: &mut TestAppContext) {
    let world = world(b"one\n", "two\n");
    world.server().lost.store(true, Ordering::Relaxed);
    let mut app = shown(&world, cx);
    assert!(app.has("diff-retry"));
    assert_eq!(fetched(&world), 0);

    world.server().lost.store(false, Ordering::Relaxed);
    app.click("diff-retry");
    app.wait();

    assert!(app.has("diff-text"));
}

#[gpui_kit::test]
fn waiting_for_the_server_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world(b"one\n", "two\n");
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = shown(&world, cx);

    app.click("diff-cancel");
    world.server().release();
    app.wait();

    assert!(!app.has("diff-close"));
    assert_eq!(fetched(&world), 0);
}

#[gpui_kit::test]
fn a_row_of_the_comparison_leads_there_and_back(cx: &mut TestAppContext) {
    let world = world(b"one\n", "two\n");
    let mut app = connected(&world, cx);
    app.click("compare");
    app.wait();
    let (line, ticked) = compared_line(&mut app);

    app.click((ElementId::from(("compare-row", line)), "differences"));
    app.wait();
    assert!(app.has("diff-text"));
    app.click("diff-back");

    assert_eq!(compared_line(&mut app), (line, ticked), "the tick stayed");

    // By keyboard, and by a double click, which keeps the tick as well.
    app.press("enter");
    app.wait();
    assert!(app.has("diff-text"));
    app.press("escape");
    app.double_click(("compare-row", line));
    app.wait();
    assert!(app.has("diff-text"));
    app.press("escape");
    assert_eq!(compared_line(&mut app), (line, ticked));
}

#[gpui_kit::test]
fn the_question_about_a_changed_server_file_shows_what_differs(cx: &mut TestAppContext) {
    let world = world(b"one\n", "one\n");
    let mut app = connected(&world, cx);
    app.click(("remote-files", INDEX));
    app.press("f4");
    world.server().write("/srv/index.html", b"theirs\n");
    world.server().touch_later("/srv/index.html");
    app.press("ctrl-a");
    app.cx.update(|window, cx| window.input("mine\n", cx));
    app.settle();
    app.press("ctrl-s");

    app.click("dialog-differences");
    app.wait();
    assert!(app.has("diff-text"));
    assert!(!app.has("dialog-overwrite"), "the question waits below");
    app.press("escape");

    assert!(app.has("dialog-overwrite"));
    assert_eq!(world.server().content("/srv/index.html"), b"theirs\n");
}

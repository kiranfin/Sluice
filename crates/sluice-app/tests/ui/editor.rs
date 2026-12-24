//! Editing server files in the editor inside Sluice.

use std::{fs, path::PathBuf, sync::atomic::Ordering};

use crate::common::{self, App, World, server::Node};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

/// Rows of the server column: the folder first, then the files by name.
const INDEX: usize = 1;
const CONF: usize = 2;

const REMOTE: &str = "/srv/nginx.conf";

fn world(content: &[u8]) -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.seed("settings.json", r#"{"edit_with":"BuiltIn"}"#);
    world.server().write(REMOTE, content);
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn edit(app: &mut App, row: usize) {
    app.click(("remote-files", row));
    app.press("f4");
}

/// Types into the text, which has the keyboard.
fn input(app: &mut App, text: &str) {
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

fn retype_all(app: &mut App, text: &str) {
    app.press("ctrl-a");
    input(app, text);
}

/// The folders Sluice keeps copies in.
fn copies(world: &World) -> usize {
    fs::read_dir(world.folder.0.join("edits")).map_or(0, Iterator::count)
}

fn launches(world: &World) -> usize {
    world.editor.0.lock().unwrap().len()
}

#[gpui_kit::test]
fn a_file_is_changed_and_saved_without_another_program(cx: &mut TestAppContext) {
    let world = world(b"worker_processes 1;\n");
    let mut app = connected(&world, cx);

    edit(&mut app, CONF);
    assert!(app.has("editor-save"));
    assert!(!app.has("editor-unsaved"));
    assert!(
        !app.has("edit-done"),
        "the status bar does not say it twice"
    );
    retype_all(&mut app, "worker_processes 4;\n");
    assert!(app.has("editor-unsaved"));
    assert_eq!(world.server().content(REMOTE), b"worker_processes 1;\n");
    app.press("ctrl-s");

    assert_eq!(world.server().content(REMOTE), b"worker_processes 4;\n");
    assert!(!app.has("editor-unsaved"));
    assert!(!app.has("submit"), "not the list of servers");
    assert_eq!(launches(&world), 0);
    app.press("escape");
    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0, "nothing is left on this PC");
}

#[gpui_kit::test]
fn keys_of_the_window_rest_while_the_editor_is_open(cx: &mut TestAppContext) {
    let world = world(b"text");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);

    app.press("ctrl-t");
    app.press("ctrl-,");

    assert_eq!(app.count("tab"), 1);
    assert!(!app.has("settings-close"));
    app.click("editor-close");
    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2);
}

#[gpui_kit::test]
fn encoding_and_line_ends_are_kept(cx: &mut TestAppContext) {
    let world = world(b"gr\xfc\xdf\r\ndich\r\n");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);

    app.press("ctrl-end");
    input(&mut app, "ö");
    app.press("ctrl-s");

    assert_eq!(
        world.server().content(REMOTE),
        b"gr\xfc\xdf\r\ndich\r\n\xf6"
    );
}

#[gpui_kit::test]
fn typing_at_a_line_end_of_a_mixed_file_keeps_it(cx: &mut TestAppContext) {
    let world = world(b"one\r\ntwo\n");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);

    app.press("ctrl-home");
    app.press("end");
    input(&mut app, "!");
    app.press("ctrl-s");

    assert_eq!(world.server().content(REMOTE), b"one!\r\ntwo\n");
}

#[gpui_kit::test]
fn a_character_the_encoding_cannot_hold_is_not_sent(cx: &mut TestAppContext) {
    let world = world(b"gr\xfc\xdf");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);

    retype_all(&mut app, "→");
    app.press("ctrl-s");

    assert_eq!(world.server().content(REMOTE), b"gr\xfc\xdf");
    assert!(app.has("editor-unsaved"));
}

#[gpui_kit::test]
fn saving_and_closing_waits_for_the_server(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().held.store(true, Ordering::Relaxed);

    retype_all(&mut app, "new");
    app.click("editor-end");
    assert!(app.has("editor-save"), "the server does not have it yet");
    world.server().release();
    app.settle();

    assert_eq!(world.server().content(REMOTE), b"new");
    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn a_failed_upload_keeps_the_editor_open_until_it_is_saved_again(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    let refused = &world.server().refused;
    refused.lock().unwrap().insert("nginx.conf".into());

    retype_all(&mut app, "new");
    app.click("editor-end");
    assert!(app.has("editor-save"));
    refused.lock().unwrap().clear();
    app.click("editor-save");

    assert_eq!(world.server().content(REMOTE), b"new");
}

#[gpui_kit::test]
fn the_question_about_a_changed_server_file_lies_above(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().touch_later(REMOTE);

    retype_all(&mut app, "mine");
    app.press("ctrl-s");
    app.click("dialog-overwrite");

    assert_eq!(world.server().content(REMOTE), b"mine");
    assert!(app.has("editor-save"));
    // The keyboard is back in the text.
    retype_all(&mut app, "again");
    app.press("ctrl-s");
    assert_eq!(world.server().content(REMOTE), b"again");
}

#[gpui_kit::test]
fn a_download_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world(b"text");
    let mut app = connected(&world, cx);
    world.server().queued.store(true, Ordering::Relaxed);

    edit(&mut app, CONF);
    assert!(app.has("editor-loading"));
    app.click("editor-cancel");

    assert!(!app.has("editor-loading"));
    assert_eq!(copies(&world), 0);
    world.server().release();
}

#[gpui_kit::test]
fn a_failed_download_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world(b"text");
    let mut app = connected(&world, cx);
    let refused = &world.server().refused;
    refused.lock().unwrap().insert("nginx.conf".into());

    edit(&mut app, CONF);
    assert!(app.has("editor-unloaded"));
    refused.lock().unwrap().clear();
    app.click("editor-retry");

    assert!(app.has("editor-save"));
}

#[gpui_kit::test]
fn a_file_that_is_not_text_can_go_to_another_program(cx: &mut TestAppContext) {
    let world = world(b"\0\x01\x02");
    let mut app = connected(&world, cx);

    edit(&mut app, CONF);
    assert!(app.has("editor-not-text"));
    app.click("editor-outside");

    assert!(!app.has("editor-not-text"));
    assert_eq!(launches(&world), 1);
    assert!(app.has("edit-done"), "edited as before");
}

#[gpui_kit::test]
fn a_file_above_the_limit_is_not_fetched(cx: &mut TestAppContext) {
    let world = world(b"text");
    let mut node = world.server().node("/srv/index.html").unwrap();
    node.size = 11 * 1024 * 1024;
    world.server().put("/srv/index.html", node);
    let mut app = connected(&world, cx);

    edit(&mut app, INDEX);
    assert!(app.has("editor-outside"));
    assert_eq!(world.server().copies.load(Ordering::Relaxed), 0);
    app.click("dialog-cancel");

    assert!(!app.has("editor-outside"));
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn a_file_above_the_limit_can_be_downloaded(cx: &mut TestAppContext) {
    let world = world(b"text");
    world.server().put(
        "/srv/index.html",
        Node {
            folder: false,
            size: 11 * 1024 * 1024,
            modified: 1,
        },
    );
    let mut app = connected(&world, cx);

    edit(&mut app, INDEX);
    app.click("dialog-confirm");
    app.wait();

    assert!(world.site().join("index.html").exists());
}

/// A saved but not uploaded copy of the built-in editor.
fn seed_leftover(world: &World) -> PathBuf {
    let folder = world.folder.0.join("edits").join("left");
    let copy = folder.join("file").join("nginx.conf");
    fs::create_dir_all(folder.join("file")).unwrap();
    fs::write(&copy, "from before").unwrap();
    let record = r#"{"server":"one","server_name":"web","remote":"/srv/nginx.conf",
        "copy":"nginx.conf","expected":{"size":3,"modified":1790000000},
        "uploaded":{"size":1,"modified":{"secs_since_epoch":1,"nanos_since_epoch":0}},
        "built_in":true}"#;
    fs::write(folder.join("edit.json"), record).unwrap();
    copy
}

#[gpui_kit::test]
fn a_save_left_from_an_earlier_run_comes_back_into_the_editor(cx: &mut TestAppContext) {
    let world = world(b"old");
    seed_leftover(&world);
    let mut app = world.start(cx);

    app.click("dialog-confirm");

    assert!(app.has("editor-save"));
    assert_eq!(world.server().content(REMOTE), b"from before");
    assert_eq!(launches(&world), 0);
}

#[gpui_kit::test]
fn the_editor_is_chosen_in_the_settings(cx: &mut TestAppContext) {
    let world = world(b"text");
    world.seed("settings.json", "{}");
    let mut app = connected(&world, cx);

    app.press("ctrl-,");
    app.click(("settings-page", 2_usize));
    assert!(app.has("editor-browse"));
    app.click("choice-edit-with");
    app.press("up");
    app.press("enter");

    assert_eq!(App::saved_setting(&world, "/edit_with"), "BuiltIn");
    assert!(!app.has("editor-browse"));
    app.click("settings-close");
    edit(&mut app, CONF);
    assert!(app.has("editor-save"));
}

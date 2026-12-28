//! Nothing typed into the editor gets lost, and a draft is never sent by itself.

use std::{fs, path::PathBuf, sync::atomic::Ordering, time::Duration, time::UNIX_EPOCH};

use crate::{
    common::{App, World},
    editor::{CONF, REMOTE, connected, copies, edit, input, launches, retype_all, world},
};
use gpui_kit::TestAppContext;

/// Lets the delay pass after which typed text is kept on this PC.
pub fn pause(app: &mut App) {
    app.cx.executor().advance_clock(Duration::from_secs(2));
    app.settle();
}

/// The drafts Sluice keeps.
pub fn drafts(world: &World) -> Vec<String> {
    let folders = fs::read_dir(world.folder.0.join("edits"))
        .into_iter()
        .flatten();
    folders
        .filter_map(|folder| fs::read_to_string(folder.unwrap().path().join("draft")).ok())
        .collect()
}

fn uploads(world: &World) -> usize {
    // The download is not counted by the server.
    world.server().copies.load(Ordering::Relaxed)
}

/// What the close button of the window does. True if the window may go.
fn close_window(app: &mut App) -> bool {
    let may = app.cx.simulate_close();
    app.settle();
    may
}

#[gpui_kit::test]
fn closing_with_changes_asks_and_can_go_on(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    retype_all(&mut app, "new");

    app.press("ctrl-w");
    assert!(app.has("dialog-discard"));
    app.press("escape");

    assert!(!app.has("dialog-discard"));
    input(&mut app, "er");
    app.press("ctrl-s");
    assert_eq!(world.server().content(REMOTE), b"newer");
}

#[gpui_kit::test]
fn changes_can_be_thrown_away_on_closing(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    retype_all(&mut app, "new");
    pause(&mut app);

    app.click("editor-close");
    app.click("dialog-discard");

    assert!(!app.has("editor-save"));
    assert_eq!(world.server().content(REMOTE), b"old");
    assert_eq!(copies(&world), 0, "not offered again either");
}

#[gpui_kit::test]
fn changes_can_be_saved_on_closing(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    retype_all(&mut app, "new");

    app.press("ctrl-w");
    app.click("dialog-confirm");

    assert_eq!(world.server().content(REMOTE), b"new");
    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn typed_text_is_kept_after_a_pause_and_not_sent(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);

    retype_all(&mut app, "typed");
    assert_eq!(drafts(&world).len(), 0, "not on every key");
    pause(&mut app);
    app.wait();

    assert_eq!(drafts(&world), ["typed"]);
    assert_eq!(world.server().content(REMOTE), b"old");
    assert_eq!(uploads(&world), 0);
    app.press("ctrl-s");
    assert_eq!(drafts(&world).len(), 0, "saved now");
}

#[gpui_kit::test]
fn quitting_with_unsaved_text_asks_and_keeps_it(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    retype_all(&mut app, "typed");

    assert!(!close_window(&mut app));
    assert_eq!(drafts(&world), ["typed"], "kept at once");
    app.click("dialog-cancel");
    // The keyboard is back in the text.
    input(&mut app, "!");
    assert!(!close_window(&mut app));
    app.click("dialog-confirm");
    app.wait();

    assert_eq!(drafts(&world), ["typed!"]);
    assert_eq!(uploads(&world), 0);
}

#[gpui_kit::test]
fn a_save_during_an_upload_follows_it(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().held.store(true, Ordering::Relaxed);

    retype_all(&mut app, "one");
    app.press("ctrl-s");
    retype_all(&mut app, "two");
    app.press("ctrl-s");
    assert!(!app.has("editor-unsaved"));
    world.server().release();
    app.settle();

    assert_eq!(world.server().content(REMOTE), b"two");
    assert_eq!(uploads(&world), 2);
    assert!(app.has("editor-save"), "no question about a changed file");
    assert!(!app.has("dialog-confirm"));
}

#[gpui_kit::test]
fn a_lost_connection_is_shown_above_the_text_and_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().lost.store(true, Ordering::Relaxed);

    retype_all(&mut app, "new");
    app.press("ctrl-s");
    assert!(app.has("editor-resend"));
    world.server().lost.store(false, Ordering::Relaxed);
    app.click("editor-resend");

    assert!(!app.has("editor-resend"));
    assert_eq!(world.server().content(REMOTE), b"new");
}

#[gpui_kit::test]
fn discarding_after_a_failed_upload_still_asks_about_the_save(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().lost.store(true, Ordering::Relaxed);
    retype_all(&mut app, "saved");
    app.press("ctrl-s");
    input(&mut app, " and typed");

    app.press("ctrl-w");
    app.click("dialog-discard");
    assert!(app.has("dialog-confirm"), "the save is not on the server");
    app.click("dialog-confirm");

    assert!(!app.has("editor-save"));
    assert_eq!(drafts(&world).len(), 0);
    assert_eq!(copies(&world), 1, "the save is offered again");
}

#[gpui_kit::test]
fn the_question_about_writing_directly_lies_above(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = connected(&world, cx);
    edit(&mut app, CONF);
    world.server().direct_only.store(true, Ordering::Relaxed);

    retype_all(&mut app, "new");
    app.press("ctrl-s");
    app.click("dialog-confirm");

    assert_eq!(world.server().content(REMOTE), b"new");
    assert!(app.has("editor-save"));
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

/// What a run that ended in the middle leaves: the copy as the server has it, and a draft.
fn seed_draft(world: &World) -> PathBuf {
    let folder = world.folder.0.join("edits").join("left");
    let copy = folder.join("file").join("nginx.conf");
    fs::create_dir_all(folder.join("file")).unwrap();
    fs::write(&copy, "old").unwrap();
    fs::write(folder.join("draft"), "from before").unwrap();
    let modified = fs::metadata(&copy).unwrap().modified().unwrap();
    let since = modified.duration_since(UNIX_EPOCH).unwrap();
    let record = format!(
        r#"{{"server":"one","server_name":"web","remote":"/srv/nginx.conf",
        "copy":"nginx.conf","expected":{{"size":3,"modified":1790000000}},
        "uploaded":{{"size":3,"modified":{{"secs_since_epoch":{},"nanos_since_epoch":{}}}}},
        "built_in":true}}"#,
        since.as_secs(),
        since.subsec_nanos()
    );
    fs::write(folder.join("edit.json"), record).unwrap();
    folder
}

#[gpui_kit::test]
fn a_draft_of_an_earlier_run_opens_without_being_sent(cx: &mut TestAppContext) {
    let world = world(b"old");
    seed_draft(&world);
    let mut app = world.start(cx);

    app.click("dialog-confirm");
    app.wait();

    assert!(app.has("editor-unsaved"));
    assert_eq!(world.server().content(REMOTE), b"old");
    assert_eq!(uploads(&world), 0);
    app.press("ctrl-s");
    assert_eq!(world.server().content(REMOTE), b"from before");
}

#[gpui_kit::test]
fn closing_a_tab_while_a_draft_waits_for_it_keeps_the_draft(cx: &mut TestAppContext) {
    let world = world(b"old");
    let folder = seed_draft(&world);
    world.server().slow_login.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click("dialog-confirm");

    app.press("ctrl-w");
    app.click("dialog-confirm");
    world.server().release();
    app.wait();

    assert!(folder.join("draft").exists());
    assert_eq!(world.server().content(REMOTE), b"old");
}

#[gpui_kit::test]
fn a_draft_of_an_earlier_run_can_be_thrown_away_in_the_editor(cx: &mut TestAppContext) {
    let world = world(b"old");
    let folder = seed_draft(&world);
    let mut app = world.start(cx);
    app.click("dialog-confirm");

    app.press("ctrl-w");
    app.click("dialog-discard");

    assert!(!folder.exists());
    assert_eq!(world.server().content(REMOTE), b"old");
}

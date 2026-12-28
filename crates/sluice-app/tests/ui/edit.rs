//! Editing server files.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

use crate::{
    common::{self, App, World},
    helpers,
};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_core::Launch;

/// Rows of the server column: the folder first, then the files by name.
const ASSETS: usize = 0;
const INDEX: usize = 1;
const NOTES: usize = 2;
const BATCH: usize = 3;
const SCRIPT: usize = 4;

const REMOTE: &str = "/srv/notes.txt";

fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    for name in ["notes.txt", "run.bat", "run.js"] {
        world.server().add_file(&format!("/srv/{name}"));
    }
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// What the editor was asked to open, oldest first.
fn opened(world: &World) -> Vec<(PathBuf, Launch)> {
    world.editor.0.lock().unwrap().clone()
}

/// Edits the file in `row` and gives back the copy the editor got.
fn edit(app: &mut App, world: &World, row: usize) -> PathBuf {
    app.click(("remote-files", row));
    app.press("f4");
    opened(world).pop().unwrap().0
}

/// Writes the copy as an editor would, and waits until Sluice has looked at it twice.
fn save(app: &mut App, copy: &Path, content: &str) {
    fs::write(copy, content).unwrap();
    app.wait();
    app.wait();
}

#[gpui_kit::test]
fn a_saved_file_goes_back_to_the_server(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    let copy = edit(&mut app, &world, NOTES);
    assert_eq!(opened(&world), [(copy.clone(), Launch::Association)]);
    assert!(!copy.starts_with(world.site()), "not into the folder pair");
    save(&mut app, &copy, "new content");

    assert_eq!(world.server().size(REMOTE), Some(11));
    app.click("edit-done");
    assert!(!copy.exists(), "nothing is left on this PC");
    assert!(!app.has("edit-done"));
}

#[gpui_kit::test]
fn only_one_server_file_can_be_edited_at_a_time(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    assert!(!app.offers("edit"));

    app.click(("remote-files", ASSETS));
    assert!(!app.offers("edit"), "a folder");
    app.click(("remote-files", NOTES));
    assert!(app.offers("edit"));
}

#[gpui_kit::test]
fn nothing_from_a_server_is_ever_run(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.double_click(("remote-files", BATCH));
    edit(&mut app, &world, SCRIPT);
    edit(&mut app, &world, INDEX);

    let launches: Vec<Launch> = opened(&world).into_iter().map(|(_, how)| how).collect();
    assert_eq!(
        launches,
        [Launch::Notepad, Launch::Notepad, Launch::Notepad]
    );
}

#[gpui_kit::test]
fn a_chosen_editor_gets_every_file_until_it_is_reset(cx: &mut TestAppContext) {
    let world = world();
    world.seed(
        "settings.json",
        r#"{"edit_with":"External","editor":"C:\\Tools\\editor.exe"}"#,
    );
    let mut app = connected(&world, cx);
    let chosen = Launch::Program(PathBuf::from(r"C:\Tools\editor.exe"));

    edit(&mut app, &world, BATCH);
    assert_eq!(opened(&world)[0].1, chosen);

    app.press("ctrl-,");
    app.click(("settings-page", 2_usize));
    app.click("editor-reset");
    assert!(App::saved_setting(&world, "/editor").is_null());
}

#[gpui_kit::test]
fn a_file_changed_by_someone_else_is_only_replaced_on_request(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, NOTES);
    world.server().touch_later(REMOTE);

    save(&mut app, &copy, "mine");
    app.click("dialog-cancel");
    assert_eq!(world.server().size(REMOTE), Some(100));

    app.click("edit-retry");
    app.click("dialog-overwrite");
    assert_eq!(world.server().size(REMOTE), Some(4));
}

#[gpui_kit::test]
fn both_versions_can_be_kept(cx: &mut TestAppContext) {
    let world = world();
    world.server().add_file("/srv/notes (2).txt");
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, 3);
    world.server().touch_later(REMOTE);

    save(&mut app, &copy, "mine");
    app.click("dialog-confirm");
    assert_eq!(world.server().size(REMOTE), Some(100));
    assert_eq!(world.server().size("/srv/notes (3).txt"), Some(4));

    save(&mut app, &copy, "mine again");
    assert_eq!(world.server().size("/srv/notes (3).txt"), Some(10));
}

#[gpui_kit::test]
fn writing_into_the_file_itself_needs_a_yes(cx: &mut TestAppContext) {
    let world = world();
    world.server().direct_only.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, NOTES);

    save(&mut app, &copy, "mine");
    assert_eq!(world.server().size(REMOTE), Some(100));
    app.click("dialog-confirm");

    assert_eq!(world.server().size(REMOTE), Some(4));
}

#[gpui_kit::test]
fn a_failed_upload_keeps_the_copy_and_can_be_repeated(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, NOTES);
    let lost = &world.server().lost;
    lost.store(true, Ordering::Relaxed);

    save(&mut app, &copy, "mine");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "mine");
    lost.store(false, Ordering::Relaxed);
    app.click("edit-retry");

    assert_eq!(world.server().size(REMOTE), Some(4));
}

#[gpui_kit::test]
fn finishing_with_unsent_changes_asks_and_keeps_them(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, NOTES);
    let lost = &world.server().lost;
    lost.store(true, Ordering::Relaxed);
    save(&mut app, &copy, "mine");

    app.click("edit-done");
    app.click("dialog-confirm");

    assert!(!app.has("edit-done"));
    assert!(copy.exists(), "offered again at the next start");
}

#[gpui_kit::test]
fn closing_a_tab_asks_and_still_sends_the_last_save(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let copy = edit(&mut app, &world, NOTES);
    // Not looked at yet.
    fs::write(&copy, "last words").unwrap();

    app.press("ctrl-w");
    app.click("dialog-cancel");
    assert!(app.has("edit-done"), "still open");
    app.press("ctrl-w");
    app.click("dialog-confirm");

    assert_eq!(world.server().size(REMOTE), Some(10));
    assert!(!copy.exists());
}

/// A changed copy as a run that ended in the middle leaves it.
fn seed_leftover(world: &World) -> PathBuf {
    let folder = world.folder.0.join("edits").join("left");
    let copy = folder.join("file").join("notes.txt");
    fs::create_dir_all(folder.join("file")).unwrap();
    fs::write(&copy, "from before").unwrap();
    let record = r#"{"server":"one","server_name":"web","remote":"/srv/notes.txt",
        "copy":"notes.txt","expected":{"size":100,"modified":1790000000},
        "uploaded":{"size":1,"modified":{"secs_since_epoch":1,"nanos_since_epoch":0}}}"#;
    fs::write(folder.join("edit.json"), record).unwrap();
    copy
}

#[gpui_kit::test]
fn changes_of_an_earlier_run_can_be_taken_up_again(cx: &mut TestAppContext) {
    let world = world();
    let copy = seed_leftover(&world);
    let mut app = world.start(cx);

    app.click("dialog-confirm");

    assert_eq!(opened(&world)[0].0, copy);
    assert_eq!(world.server().size(REMOTE), Some(11));
}

#[gpui_kit::test]
fn changes_of_an_earlier_run_can_wait(cx: &mut TestAppContext) {
    let world = world();
    let copy = seed_leftover(&world);
    let mut app = world.start(cx);

    app.click("dialog-cancel");

    assert!(!app.has("dialog-cancel"));
    assert!(copy.exists());
}

#[gpui_kit::test]
fn changes_of_an_earlier_run_can_be_thrown_away(cx: &mut TestAppContext) {
    let world = world();
    let copy = seed_leftover(&world);
    let mut app = world.start(cx);

    app.click("dialog-discard");

    assert!(!copy.exists());
    assert_eq!(world.server().size(REMOTE), Some(100));
}

#[gpui_kit::test]
fn the_note_of_an_edited_file_gives_way_before_its_name(cx: &mut TestAppContext) {
    let world = world();
    world.server().add_file("/srv/a.html");
    let mut app = connected(&world, cx);
    // So narrow that the name column is as small as it gets.
    app.resize(820., 760.);
    let row = helpers::names(&mut app, "remote-files")
        .iter()
        .position(|name| name == "a.html")
        .expect("the file is listed");

    edit(&mut app, &world, row);

    // The test font gives every letter six tenths of the text size.
    let needed = 6. * 7.8;
    let name = app.cx.update(|window, _| {
        let of = |part: &'static str| {
            let id = ElementId::from((ElementId::from(("remote-files", row)), part));
            f32::from(window.find(id).bounds().size.width)
        };
        // Beside the name stand the icon, two gaps and the note.
        of("name") - of("note") - 32.
    });
    assert!(name >= needed, "the name is cut: {name} of {needed}");
}

#[gpui_kit::test]
fn the_search_offers_to_edit_in_another_program(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"BuiltIn"}"#);
    let mut app = connected(&world, cx);
    app.click(("remote-files", NOTES));

    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input("programm", cx));
    app.press("enter");

    assert_eq!(opened(&world).len(), 1);
}

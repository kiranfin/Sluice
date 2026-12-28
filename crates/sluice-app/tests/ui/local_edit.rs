//! Editing files of this PC in the editor inside Sluice.

use std::{
    fs::{self, File},
    path::PathBuf,
    time::UNIX_EPOCH,
};

use crate::{
    common::{App, World},
    editor::{connected, copies, input, launches, world},
    editor_safety::{drafts, pause},
};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};

const NAME: &str = "notes.txt";
/// The only file of the local folder of the pair.
const ROW: (&str, usize) = ("local-files", 0);

fn with_file(content: &[u8]) -> (World, PathBuf) {
    let world = world(b"server");
    let path = world.site().join(NAME);
    fs::write(&path, content).unwrap();
    (world, path)
}

fn open<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = connected(world, cx);
    app.double_click(ROW);
    app
}

/// Types at the end of the text.
fn append(app: &mut App, text: &str) {
    app.press("ctrl-end");
    input(app, text);
}

/// Lets the looks at the disk pass that notice what another program did.
fn look(app: &mut App) {
    for _ in 0..3 {
        app.wait();
    }
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn said(app: &mut App) -> String {
    label(app, "editor-state")
}

#[gpui_kit::test]
fn a_file_of_this_pc_is_saved_byte_for_byte(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"gr\xfc\xdf\r\ndich\r\n");
    let mut app = open(&world, cx);

    append(&mut app, "\u{f6}");
    app.press("ctrl-s");

    assert_eq!(fs::read(&path).unwrap(), b"gr\xfc\xdf\r\ndich\r\n\xf6");
    assert!(said(&mut app).starts_with("Gespeichert, "));
    assert!(world.server().node("/srv/notes.txt").is_none(), "only here");
    assert_eq!(launches(&world), 0);
    app.press("ctrl-w");
    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0, "nothing is left on this PC");
}

#[gpui_kit::test]
fn a_change_elsewhere_is_read_when_nothing_is_unsaved(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old\n");
    let mut app = open(&world, cx);

    fs::write(&path, "from outside\n").unwrap();
    look(&mut app);

    assert_eq!(said(&mut app), "Neu geladen");
    assert!(!app.has("editor-outside-bar"));
    append(&mut app, "mine");
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"from outside\nmine");
}

/// Unsaved text in the editor, and then another program writes the file.
fn changed_on_both_sides<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = open(world, cx);
    append(&mut app, " mine");
    fs::write(world.site().join(NAME), "from outside").unwrap();
    look(&mut app);
    assert!(app.has("editor-outside-bar"));
    app
}

#[gpui_kit::test]
fn saving_over_a_change_elsewhere_can_keep_both(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = changed_on_both_sides(&world, cx);

    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"from outside", "asked first");
    app.click("dialog-confirm");

    let beside = world.site().join("notes (2).txt");
    assert_eq!(fs::read(&beside).unwrap(), b"old mine");
    assert_eq!(fs::read(&path).unwrap(), b"from outside");
    append(&mut app, "!");
    app.press("ctrl-s");
    assert_eq!(fs::read(&beside).unwrap(), b"old mine!", "the tab follows");
}

#[gpui_kit::test]
fn saving_over_a_change_elsewhere_can_overwrite_or_be_given_up(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = changed_on_both_sides(&world, cx);

    app.press("ctrl-s");
    app.click("dialog-cancel");
    assert_eq!(fs::read(&path).unwrap(), b"from outside");
    assert!(app.has("editor-unsaved") || app.has("editor-outside-bar"));
    app.press("ctrl-s");
    app.click("dialog-discard");

    assert_eq!(fs::read(&path).unwrap(), b"old mine");
    assert!(!app.has("editor-outside-bar"));
}

#[gpui_kit::test]
fn a_change_elsewhere_can_be_compared_and_taken(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = changed_on_both_sides(&world, cx);

    app.click("editor-compare");
    assert!(app.has("diff-close"));
    app.press("escape");
    app.click("editor-reload");

    assert!(!app.has("editor-outside-bar"));
    assert_eq!(said(&mut app), "Neu geladen");
    append(&mut app, "!");
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"from outside!");
}

#[gpui_kit::test]
fn saving_a_file_that_is_gone_makes_it_again(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);

    fs::remove_file(&path).unwrap();
    look(&mut app);

    assert!(app.has("editor-outside-bar"));
    assert!(!app.has("editor-reload"), "there is nothing to read");
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert!(!app.has("editor-outside-bar"));
}

#[gpui_kit::test]
fn a_file_renamed_in_sluice_takes_its_tab_along(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);
    app.press("escape");

    app.click(ROW);
    app.press("f2");
    app.retype("row-name", "renamed.txt");
    app.press("enter");
    app.click("editor-back");
    append(&mut app, "!");
    app.press("ctrl-s");

    assert_eq!(fs::read(world.site().join("renamed.txt")).unwrap(), b"old!");
    assert!(!path.exists());
}

fn set_read_only(path: &PathBuf, read_only: bool) {
    let mut rights = fs::metadata(path).unwrap().permissions();
    rights.set_readonly(read_only);
    fs::set_permissions(path, rights).unwrap();
}

#[gpui_kit::test]
fn a_read_only_file_keeps_the_text_and_says_why(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    set_read_only(&path, true);
    let mut app = open(&world, cx);

    append(&mut app, "!");
    app.press("ctrl-s");

    assert_eq!(
        said(&mut app),
        "Nicht gespeichert: Die Datei ist schreibgesch\u{fc}tzt."
    );
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(drafts(&world), ["old!"], "kept on this PC");
    app.press("ctrl-w");
    assert!(app.has("dialog-discard"), "it is not saved");
    app.press("escape");
    set_read_only(&path, false);
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"old!");
    assert_eq!(drafts(&world).len(), 0);
}

#[gpui_kit::test]
fn a_file_another_program_holds_is_not_emptied(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);
    append(&mut app, "!");
    let other = File::options().write(true).open(&path).unwrap();
    other.lock().unwrap();

    app.press("ctrl-s");

    assert_eq!(
        said(&mut app),
        "Nicht gespeichert: Ein anderes Programm h\u{e4}lt die Datei offen."
    );
    drop(other);
    assert_eq!(fs::read(&path).unwrap(), b"old");
}

#[gpui_kit::test]
fn save_and_close_stays_open_when_the_file_cannot_be_written(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    set_read_only(&path, true);
    let mut app = open(&world, cx);
    append(&mut app, "!");

    app.click("editor-end");

    assert!(app.has("editor-save"));
    set_read_only(&path, false);
    app.click("editor-end");
    assert!(!app.has("editor-save"));
    assert_eq!(fs::read(&path).unwrap(), b"old!");
}

#[gpui_kit::test]
fn the_menu_edits_here_or_gives_the_file_itself_to_a_program(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = connected(&world, cx);

    app.right_click(ROW);
    app.choose("Mit externem Programm bearbeiten");

    assert!(!app.has("editor-save"));
    assert_eq!(world.editor.0.lock().unwrap()[0].0, path);
    assert_eq!(copies(&world), 0);
    app.right_click(ROW);
    app.choose("Bearbeiten");
    assert!(app.has("editor-save"));
}

#[gpui_kit::test]
fn a_page_without_text_offers_no_download(cx: &mut TestAppContext) {
    let (world, _) = with_file(b"\0\x01");
    let mut app = open(&world, cx);

    assert!(app.has("editor-outside"));
    assert!(!app.has("editor-download"));
}

#[gpui_kit::test]
fn saving_and_uploading_sends_the_file_to_its_linked_folder(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);
    append(&mut app, "!");

    app.click("editor-upload");

    assert_eq!(fs::read(&path).unwrap(), b"old!");
    assert_eq!(world.server().content("/srv/notes.txt"), b"old!");
}

#[gpui_kit::test]
fn saving_and_uploading_asks_when_the_server_is_newer(cx: &mut TestAppContext) {
    let (world, _) = with_file(b"old");
    world.server().write("/srv/notes.txt", b"theirs");
    world.server().touch_later("/srv/notes.txt");
    let mut app = open(&world, cx);
    append(&mut app, "!");

    app.click("editor-upload");

    assert!(app.has("dialog-confirm"));
    let before = world.server().content("/srv/notes.txt");
    app.click("dialog-confirm");
    assert_ne!(world.server().content("/srv/notes.txt"), before);
    assert_eq!(world.server().content("/srv/notes.txt"), b"old!");
}

#[gpui_kit::test]
fn a_file_outside_every_linked_folder_has_no_upload(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(crate::common::FINGERPRINT);
    fs::write(world.folder.0.join("home").join(NAME), "old").unwrap();
    let mut app = open(&world, cx);

    assert!(app.has("editor-save"));
    assert!(!app.has("editor-upload"));
}

#[gpui_kit::test]
fn upload_on_save_makes_the_button_needless(cx: &mut TestAppContext) {
    let (world, _) = with_file(b"old");
    let mut servers: serde_json::Value =
        serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["upload_on_save"] = true.into();
    world.seed("servers.json", &servers.to_string());
    let mut app = open(&world, cx);

    assert!(app.has("editor-save"));
    assert!(!app.has("editor-upload"));
}

/// What a run that ended in the middle leaves of a file of this PC.
fn seed_draft(world: &World, path: &PathBuf) {
    let metadata = fs::metadata(path).unwrap();
    let since = metadata.modified().unwrap().duration_since(UNIX_EPOCH);
    let since = since.unwrap();
    let folder = world.folder.0.join("edits").join("left");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("draft"), "from before").unwrap();
    let record = serde_json::json!({
        "local": path,
        "built_in": true,
        "uploaded": {
            "size": metadata.len(),
            "modified": {
                "secs_since_epoch": since.as_secs(),
                "nanos_since_epoch": since.subsec_nanos(),
            },
        },
    });
    fs::write(folder.join("edit.json"), record.to_string()).unwrap();
}

#[gpui_kit::test]
fn unsaved_text_of_a_file_of_this_pc_is_offered_again(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    seed_draft(&world, &path);
    let mut app = world.start(cx);

    app.click("dialog-confirm");

    assert!(app.has("editor-unsaved") || app.has("editor-save"));
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"from before");
}

#[gpui_kit::test]
fn a_file_written_since_the_crash_is_asked_about_before_saving(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    seed_draft(&world, &path);
    fs::write(&path, "written since").unwrap();
    let mut app = world.start(cx);

    app.click("dialog-confirm");

    assert!(app.has("editor-outside-bar"));
    app.press("ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), b"written since");
    app.click("dialog-discard");
    assert_eq!(fs::read(&path).unwrap(), b"from before");
}

#[gpui_kit::test]
fn that_offer_can_be_thrown_away(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    seed_draft(&world, &path);
    let mut app = world.start(cx);

    app.click("dialog-discard");

    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0);
    assert_eq!(fs::read(&path).unwrap(), b"old");
}

#[gpui_kit::test]
fn typed_text_of_a_file_of_this_pc_is_kept_after_a_pause(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);

    append(&mut app, " typed");
    pause(&mut app);

    assert_eq!(drafts(&world), ["old typed"]);
    assert_eq!(fs::read(&path).unwrap(), b"old");
}

#[gpui_kit::test]
fn quitting_with_unsaved_text_of_this_pc_asks_and_keeps_it(cx: &mut TestAppContext) {
    let (world, path) = with_file(b"old");
    let mut app = open(&world, cx);
    append(&mut app, " typed");

    let may_go = app.cx.simulate_close();
    app.settle();

    assert!(!may_go);
    assert_eq!(drafts(&world), ["old typed"]);
    assert_eq!(fs::read(&path).unwrap(), b"old");
}

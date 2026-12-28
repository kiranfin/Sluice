//! Comparing, copying and changing files.

use std::{fs, sync::atomic::Ordering};

use crate::common::{self, App, World, name_of};
use gpui_kit::TestAppContext;

/// Rows of both columns: folders first, then by name.
const ASSETS: usize = 0;
const INDEX: usize = 1;
const NEW: usize = 2;

/// A linked pair: `index.html` differs, `new.txt` and `.env` only exist here.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    world.write_local("index.html", "<h1>changed</h1>");
    world.write_local("new.txt", "new");
    world.write_local(".env", "SECRET=1");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn upload_all_sends_new_and_changed_files_but_never_the_secrets(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.wait();

    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
    assert_eq!(world.server().size("/srv/index.html"), Some(16));
    assert_eq!(world.server().size("/srv/.env"), Some(100), "ignored");
    assert!(!app.offers("upload-all"), "nothing is left to send");
}

#[gpui_kit::test]
fn a_server_that_does_not_keep_file_times_is_remembered(cx: &mut TestAppContext) {
    let world = world();
    world.server().forgets_times.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.wait();

    assert!(!app.offers("upload-all"), "nothing looks changed");
    assert!(world.saved("synced.json").contains("/srv/new.txt"));
}

#[gpui_kit::test]
fn a_newer_server_file_is_only_overwritten_after_a_yes(cx: &mut TestAppContext) {
    let world = world();
    world.server().touch_later("/srv/index.html");
    fs::remove_file(world.site().join("new.txt")).unwrap();
    let mut app = connected(&world, cx);
    assert!(
        !app.offers("upload-all"),
        "upload all leaves newer files alone"
    );

    app.click(("local-files", INDEX));
    app.click("upload");
    app.click("dialog-cancel");
    assert_eq!(world.server().size("/srv/index.html"), Some(100));

    app.click(("local-files", INDEX));
    app.click("upload");
    app.click("dialog-confirm");
    assert_eq!(world.server().size("/srv/index.html"), Some(16));
}

#[gpui_kit::test]
fn uploading_a_folder_again_sends_nothing(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("assets/app.js", "go");
    let mut app = connected(&world, cx);
    app.click(("local-files", ASSETS));
    app.click("upload");
    app.wait();
    assert_eq!(world.server().size("/srv/assets/app.js"), Some(2));
    assert!(!app.has("close-note"), "there was nothing to say");

    app.click(("local-files", ASSETS));
    app.click("upload");
    app.wait();

    assert_eq!(world.server().copies.load(Ordering::Relaxed), 1);
    assert!(app.has("close-note"), "says why nothing went");
}

#[gpui_kit::test]
fn a_selection_can_be_downloaded(cx: &mut TestAppContext) {
    let world = world();
    fs::remove_file(world.site().join("index.html")).unwrap();
    let mut app = connected(&world, cx);

    app.click(("remote-files", INDEX));
    app.click("download");

    let downloaded = fs::read(world.site().join("index.html")).unwrap();
    assert_eq!(downloaded.len(), 100);
}

#[gpui_kit::test]
fn dragging_a_file_to_the_other_column_copies_it(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    // Over a file row the column itself takes it.
    app.drag(name_of("local-files", NEW), ("remote-files", INDEX));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));

    // Onto a folder row, the file goes into that folder.
    app.drag(name_of("local-files", INDEX), ("remote-files", ASSETS));
    assert_eq!(world.server().size("/srv/assets/index.html"), Some(16));
}

#[gpui_kit::test]
fn files_from_the_explorer_go_into_the_server_folder(cx: &mut TestAppContext) {
    let world = world();
    let elsewhere = world.folder.0.join("photo.jpg");
    fs::write(&elsewhere, "1234").unwrap();
    let mut app = connected(&world, cx);

    app.drop_from_explorer(&[elsewhere], ("remote-files", INDEX));

    assert_eq!(world.server().size("/srv/photo.jpg"), Some(4));
}

#[gpui_kit::test]
fn deleting_on_the_server_asks_first(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("remote-files", INDEX));

    app.press("delete");
    app.click("dialog-cancel");
    assert!(world.server().node("/srv/index.html").is_some());

    app.click("delete");
    app.click("dialog-confirm");
    assert!(world.server().node("/srv/index.html").is_none());
}

#[gpui_kit::test]
fn deleting_on_this_pc_goes_to_the_recycle_bin(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("local-files", NEW));

    app.click("delete");
    app.click("dialog-confirm");

    assert_eq!(*world.bin.0.lock().unwrap(), [world.site().join("new.txt")]);
}

#[gpui_kit::test]
fn renaming_refuses_a_taken_name(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("remote-files", INDEX));
    app.click("rename");

    app.retype("row-name", "assets");
    app.press("enter");
    assert!(
        app.has("remote-refusal"),
        "the field stays open and says why"
    );
    assert!(app.has("row-name"));

    app.retype("row-name", "start.html");
    app.press("enter");
    assert!(!app.has("row-name"));
    assert!(world.server().node("/srv/start.html").is_some());
    assert!(world.server().node("/srv/index.html").is_none());
}

#[gpui_kit::test]
fn a_new_folder_appears_where_it_was_asked_for(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.right_click(("remote-files", INDEX));
    app.choose("Neuer Ordner");
    app.retype("row-name", "css");
    assert!(
        world.server().node("/srv/css").is_none(),
        "not before Enter"
    );
    app.press("enter");

    assert!(
        world
            .server()
            .node("/srv/css")
            .is_some_and(|node| node.folder)
    );
}

#[gpui_kit::test]
fn going_into_a_folder_leaves_the_other_column_where_it_is(cx: &mut TestAppContext) {
    let world = world();
    fs::create_dir_all(world.site().join("drafts")).unwrap();
    let mut app = connected(&world, cx);
    let (assets, drafts) = (0_usize, 1_usize);

    // Only this PC has it.
    app.double_click(("local-files", drafts));
    assert!(app.has(("remote-files", INDEX)), "the server stayed");
    app.press("backspace");

    app.double_click(("remote-files", assets));
    assert!(app.has(("local-files", NEW)), "this PC stayed");
    assert!(!app.offers("upload-all"), "these are not the same place");

    app.double_click(("local-files", assets));
    assert!(!app.has(("local-files", 0_usize)), "assets here is empty");
}

#[gpui_kit::test]
fn a_server_without_folders_offers_to_link_the_ones_on_screen(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("new.txt", "new");
    let mut app = connected(&world, cx);
    assert!(!app.has("link-folders"), "not for the home folder");

    app.double_click(("local-files", 0_usize));
    app.click("link-folders");

    assert!(
        world
            .saved("servers.json")
            .contains("\"remote_dir\": \"/srv\"")
    );
    assert!(app.offers("upload-all"));
}

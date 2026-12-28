//! Live servers: what marks them, and what is asked before something changes there.

use std::{fs, sync::atomic::Ordering};

use crate::common::{self, App, World};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};

/// Rows of the local column.
const NEW: usize = 1;
/// The row of `index.html` on the server, below the folder.
const SERVER_INDEX: usize = 1;
/// The lines of the comparison, by path.
const LOGO_LINE: usize = 0;
const INDEX_LINE: usize = 1;

/// A linked pair: `index.html` differs and `new.txt` only exists here.
fn pair() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("index.html", "<h1>changed</h1>");
    world.write_local("new.txt", "new");
    world
}

/// The same with the server marked as a live one.
fn live_pair() -> World {
    let world = pair();
    let mut servers: serde_json::Value =
        serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["production"] = true.into();
    world.seed("servers.json", &servers.to_string());
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn sent(world: &World) -> usize {
    world.server().copies.load(Ordering::Relaxed)
}

#[gpui_kit::test]
fn a_live_server_is_marked_in_the_list_the_tab_and_the_status_bar(cx: &mut TestAppContext) {
    let world = live_pair();
    let mut app = connected(&world, cx);

    assert_eq!(label(&mut app, ("nav-server", 0_usize)), "web, Live-Server");
    assert!(label(&mut app, ("tab", 0_usize)).ends_with(", Live-Server"));
    assert_eq!(label(&mut app, "status-live"), "Live-Server");
}

#[gpui_kit::test]
fn another_server_has_none_of_these_marks_and_is_not_asked(cx: &mut TestAppContext) {
    let world = pair();
    let mut app = connected(&world, cx);
    assert_eq!(label(&mut app, ("nav-server", 0_usize)), "web");
    assert!(!label(&mut app, ("tab", 0_usize)).contains("Live"));
    assert!(!app.has("status-live"));

    app.click("upload-all");
    app.wait();

    assert!(!app.has("dialog-confirm"));
    assert_eq!(sent(&world), 2);
}

#[gpui_kit::test]
fn upload_all_to_a_live_server_waits_for_a_yes(cx: &mut TestAppContext) {
    let world = live_pair();
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.wait();
    assert_eq!(
        label(&mut app, "dialog-title"),
        "2 Dateien auf den Live-Server hochladen?, Live-Server"
    );
    app.press("escape");
    app.wait();
    assert!(!app.has("dialog-confirm"));
    assert_eq!(sent(&world), 0, "Escape sends nothing");

    app.click("upload-all");
    app.click("dialog-confirm");
    app.wait();
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
    assert_eq!(world.server().size("/srv/index.html"), Some(16));
}

#[gpui_kit::test]
fn a_single_upload_to_a_live_server_is_not_asked(cx: &mut TestAppContext) {
    let world = live_pair();
    let mut app = connected(&world, cx);

    app.click(("local-files", NEW));
    app.click("upload");
    app.wait();

    assert!(!app.has("dialog-confirm"));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

#[gpui_kit::test]
fn replacing_newer_files_on_a_live_server_is_one_question(cx: &mut TestAppContext) {
    let world = live_pair();
    world.server().touch_later("/srv/index.html");
    let mut app = connected(&world, cx);
    app.click("compare");
    app.wait();
    app.click(("compare-row", INDEX_LINE));

    app.click("compare-upload");
    assert_eq!(
        label(&mut app, "dialog-confirm"),
        "Überschreiben und hochladen"
    );
    app.press("escape");
    app.wait();
    assert!(app.has("compare-upload"), "back in the comparison");
    assert_eq!(sent(&world), 0, "Escape sends nothing");

    app.click("compare-upload");
    app.click("dialog-confirm");
    app.wait();
    assert!(!app.has("dialog-confirm"), "nothing else is asked");
    assert_eq!(world.server().size("/srv/index.html"), Some(16));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

#[gpui_kit::test]
fn deleting_on_a_live_server_says_that_it_is_one(cx: &mut TestAppContext) {
    let world = live_pair();
    let mut app = connected(&world, cx);

    app.click(("remote-files", SERVER_INDEX));
    app.click("delete");
    assert_eq!(
        label(&mut app, "dialog-title"),
        "index.html von web löschen?, Live-Server"
    );
    assert!(app.has("dialog-live"));
    app.press("escape");
    assert_eq!(world.server().size("/srv/index.html"), Some(100));

    app.click("compare");
    app.wait();
    app.click(("compare-row", LOGO_LINE));
    app.click("compare-delete");
    assert!(app.has("dialog-live"), "the comparison asks the same way");
}

#[gpui_kit::test]
fn the_form_marks_a_server_as_a_live_one(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_two_servers();
    let mut app = world.start(cx);
    app.click("nav-servers");

    app.click("live-server");
    app.click("save");

    let saved: serde_json::Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    assert_eq!(saved[0]["production"], true);
    assert_eq!(saved[1]["production"], false);
    assert_eq!(
        label(&mut app, ("manage-server", 0_usize)),
        "web, Live-Server"
    );
}

#[gpui_kit::test]
fn a_new_empty_folder_for_a_live_server_is_asked_about_too(cx: &mut TestAppContext) {
    let world = live_pair();
    fs::remove_file(world.site().join("new.txt")).unwrap();
    fs::remove_file(world.site().join("index.html")).unwrap();
    fs::create_dir_all(world.site().join("cache")).unwrap();
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.wait();
    assert_eq!(
        label(&mut app, "dialog-title"),
        "cache auf den Live-Server hochladen?, Live-Server"
    );
    app.press("escape");

    assert!(world.server().node("/srv/cache").is_none());
}

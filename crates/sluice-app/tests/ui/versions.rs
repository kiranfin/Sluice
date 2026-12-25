//! Earlier versions of server files: kept by uploads, compared, restored and deleted.

use crate::common::{self, App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

/// `index.html` in the server column, after the folder.
const INDEX: usize = 1;
const MENU: &str = "Frühere Versionen";
/// Position of "Versionen" among the pages of the settings.
const PAGE: usize = 3;

/// A linked pair with another `index.html` on each side.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().write("/srv/index.html", b"old\n");
    world.write_local("index.html", "new\n");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// Uploads the local `index.html` over the one on the server.
fn upload(app: &mut App<'_>) {
    app.click(("local-files", 0_usize));
    app.click("upload");
    app.wait();
}

fn open_versions(app: &mut App<'_>) {
    app.right_click(("remote-files", INDEX));
    app.choose(MENU);
}

fn settings_page(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click(("settings-page", PAGE));
}

/// Whether the saved list names `index.html`.
fn kept(world: &World) -> bool {
    world.saved("versions.json").contains("/srv/index.html")
}

fn there(world: &World) -> Vec<u8> {
    world.server().content("/srv/index.html")
}

/// The folders that copies for restoring are made in.
fn copies(world: &World) -> usize {
    std::fs::read_dir(world.folder.0.join("edits")).map_or(0, Iterator::count)
}

#[gpui_kit::test]
fn an_upload_keeps_what_it_replaced_and_it_can_be_restored(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    upload(&mut app);
    assert_eq!(there(&world), b"new\n");

    open_versions(&mut app);
    assert!(app.has(("version-row", 0_usize)) && !app.has(("version-row", 1_usize)));
    app.click(("version-restore", 0_usize));
    app.wait();

    assert_eq!(there(&world), b"old\n");
    assert!(app.has("versions-said"));
    assert!(app.has(("version-row", 1_usize)), "what was replaced");
    assert_eq!(copies(&world), 0, "the copy is gone again");
    app.press("escape");
    assert!(!app.has("versions-close"));
}

#[gpui_kit::test]
fn a_version_can_be_compared_and_restored_from_there(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    upload(&mut app);
    open_versions(&mut app);

    app.click(("version-compare", 0_usize));
    app.wait();
    assert!(app.has("diff-text"));
    app.click("diff-restore");
    app.wait();

    assert!(!app.has("diff-close"), "back at the list");
    assert_eq!(there(&world), b"old\n");
}

#[gpui_kit::test]
fn saving_in_the_editor_keeps_a_version(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.click(("remote-files", INDEX));
    app.press("f4");
    app.press("ctrl-a");
    app.cx.update(|window, cx| window.input("edited\n", cx));
    app.settle();
    app.press("ctrl-s");
    app.wait();

    assert_eq!(there(&world), b"edited\n");
    assert!(kept(&world));
}

#[gpui_kit::test]
fn a_file_that_is_not_kept_is_only_restored_over_after_a_yes(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    upload(&mut app);
    settings_page(&mut app);
    app.click("keep-versions");
    app.click("settings-close");
    open_versions(&mut app);

    app.click(("version-restore", 0_usize));
    app.press("escape");
    assert!(app.has(("version-row", 0_usize)), "back at the list");
    assert!(!app.has("versions-confirm"));
    app.click(("version-restore", 0_usize));
    app.click("versions-close");
    assert!(app.has(("version-row", 0_usize)), "back at the list");
    assert_eq!(there(&world), b"new\n");
    app.click(("version-restore", 0_usize));
    app.click("versions-confirm");
    app.wait();

    assert_eq!(there(&world), b"old\n");
    assert!(!app.has(("version-row", 1_usize)));
}

#[gpui_kit::test]
fn a_server_can_be_left_out(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.scroll_form_down();
    app.click("keep-versions");
    app.click("save");
    assert!(
        world
            .saved("servers.json")
            .contains(r#""no_versions": true"#)
    );
    app.click("close-manager");

    app.click(("server", 0_usize));
    upload(&mut app);
    open_versions(&mut app);

    assert_eq!(there(&world), b"new\n");
    assert!(!app.has(("version-row", 0_usize)));
    assert!(!kept(&world));
}

#[gpui_kit::test]
fn deleting_all_versions_asks_first(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    upload(&mut app);
    settings_page(&mut app);

    app.click("versions-delete");
    app.press("escape");
    assert!(
        !app.has("versions-delete-confirm"),
        "only the question is gone"
    );
    app.click("versions-delete");
    app.click("versions-keep");
    assert!(kept(&world));
    app.click("versions-delete");
    app.click("versions-delete-confirm");

    assert!(!kept(&world));
    assert!(!app.offers("versions-delete"), "nothing is left");
}

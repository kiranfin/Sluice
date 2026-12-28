//! What stays true when the connection breaks, or an answer is a long time coming.

use std::{fs, sync::atomic::Ordering, time::Duration};

use crate::common::{self, App, World, name_of};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_core::EntryKind;
use sluice_remote::{ArchiveFailure, RemoteError, SearchEnd};

const WEB: (&str, usize) = ("server", 0);
/// The button below a server list that could not be read.
const RECONNECT: (&str, usize) = ("remote-files", 0);
const SERVER_INDEX: usize = 1;

fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("index.html", "<h1>old</h1>");
    world
}

/// The same with upload on save.
fn saving() -> World {
    let world = world();
    let mut servers: serde_json::Value =
        serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["upload_on_save"] = true.into();
    world.seed("servers.json", &servers.to_string());
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn pass(app: &mut App<'_>, seconds: u64) {
    app.cx
        .executor()
        .advance_clock(Duration::from_secs(seconds));
    app.settle();
}

fn cut(world: &World, cut: bool) {
    world.server().lists_fail.store(cut, Ordering::Relaxed);
}

/// Writes a file of the pair, reports it and lets the quiet pass.
fn save(world: &World, app: &mut App<'_>, content: &str) {
    world.write_local("index.html", content);
    world.watcher.saved(&world.site().join("index.html"));
    app.settle();
    app.wait();
}

fn there(world: &World) -> String {
    String::from_utf8(world.server().content("/srv/index.html")).unwrap()
}

#[gpui_kit::test]
fn a_save_without_a_connection_goes_up_later(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    cut(&world, true);

    save(&world, &mut app, "<h1>new</h1>");
    let news = label(&mut app, "save-news");
    assert!(news.starts_with("index.html nicht hochgeladen:"), "{news}");
    assert!(news.ends_with("Wird erneut versucht."), "{news}");

    cut(&world, false);
    pass(&mut app, 30);
    pass(&mut app, 1);

    assert_eq!(there(&world), "<h1>new</h1>");
    assert_eq!(label(&mut app, "save-news"), "index.html hochgeladen");
}

#[gpui_kit::test]
fn a_waiting_save_does_not_replace_a_newer_server_file(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    cut(&world, true);
    save(&world, &mut app, "<h1>new</h1>");

    world.server().touch_later("/srv/index.html");
    cut(&world, false);
    pass(&mut app, 30);
    pass(&mut app, 1);

    assert_eq!(world.server().copies.load(Ordering::Relaxed), 0);
    assert!(app.has("save-differences"), "it is held back");
}

#[gpui_kit::test]
fn a_waiting_save_goes_up_after_connecting_again(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    cut(&world, true);
    save(&world, &mut app, "<h1>new</h1>");
    app.click(name_of("remote-files", SERVER_INDEX));
    app.press("f5");
    app.wait();

    cut(&world, false);
    app.click(RECONNECT);
    app.wait();
    pass(&mut app, 1);

    assert_eq!(there(&world), "<h1>new</h1>");
}

#[gpui_kit::test]
fn a_comparison_keeps_its_ticks_and_sends_nothing_on_old_data(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("fresh.txt", "new here");
    let mut app = connected(&world, cx);
    app.click("compare");
    app.wait();
    let rows = app.count("compare-row");
    cut(&world, true);

    app.click("compare-upload");
    app.wait();

    assert_eq!(world.server().transfers(), 0);
    assert_eq!(app.count("compare-row"), rows, "the comparison stays");
    assert!(app.has("compare-upload"));
}

#[gpui_kit::test]
fn what_a_search_found_stays_when_the_connection_breaks(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;
    app.press("ctrl-shift-f");
    app.fill("search-text", "logo");
    app.press("enter");
    searches.name(0, "/srv/assets/logo.svg", EntryKind::File);
    searches.end(0, SearchEnd::Failed(RemoteError::Disconnected), 0);
    app.wait();

    assert!(app.has(("search-hit", 0_usize)));
    assert!(label(&mut app, "search-facts").starts_with("Die Verbindung ist weg"));
    app.click("search-again");
    assert_eq!(searches.count(), 2);
}

#[gpui_kit::test]
fn a_move_cut_off_says_what_moved_and_offers_no_way_back(cx: &mut TestAppContext) {
    let world = world();
    world.server().add_file("/srv/a.txt");
    world.server().add_file("/srv/b.txt");
    let mut app = connected(&world, cx);
    world.server().renames_left.store(1, Ordering::SeqCst);

    app.click(("remote-files", 1_usize));
    app.press("shift-down");
    app.drag(name_of("remote-files", 2), ("remote-files", 0_usize));
    app.wait();

    assert!(!app.has("said"), "nothing to take back");
    assert!(app.has("close-note"), "what did not move is told");
    assert!(world.server().node("/srv/assets/a.txt").is_some());
    assert!(world.server().node("/srv/b.txt").is_some());
}

#[gpui_kit::test]
fn an_unpack_cut_off_does_not_claim_to_know_the_end(cx: &mut TestAppContext) {
    let world = world();
    world.server().add_file("/srv/shop.tar.gz");
    let mut app = connected(&world, cx);
    app.right_click(name_of("remote-files", 2));
    app.choose("Entpacken …");
    app.click("dialog-confirm");

    let lost = ArchiveFailure::Remote(RemoteError::Disconnected);
    world.server().archives.fail(0, lost);
    app.wait();

    assert!(!app.has("dialog-title"));
    assert!(app.has("close-note"));
    pass(&mut app, 60);
    assert_eq!(world.server().archives.count(), 1, "nothing is repeated");
}

#[gpui_kit::test]
fn connecting_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world();
    world.server().slow_login.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click(WEB);

    app.click("remote-wait-cancel");
    world.server().release();
    app.wait();

    assert!(!app.has("remote-wait-cancel"));
    assert!(!app.has(name_of("remote-files", SERVER_INDEX)));
}

#[gpui_kit::test]
fn a_folder_that_takes_long_can_be_given_up(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    world.server().slow_lists.store(true, Ordering::Relaxed);
    app.double_click(name_of("remote-files", 0));
    assert!(!app.has("remote-wait-cancel"), "not at once");
    pass(&mut app, 2);

    app.click("remote-wait-cancel");
    world.server().release();
    app.wait();

    assert!(
        !app.has(name_of("remote-files", 0)),
        "the late answer is ignored"
    );
    app.click(RECONNECT);
    app.wait();
    assert!(app.has(name_of("remote-files", 0)));
}

#[gpui_kit::test]
fn looking_through_a_selection_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world();
    fs::create_dir_all(world.site().join("assets")).unwrap();
    world.write_local("assets/new.svg", "<svg/>");
    let mut app = connected(&world, cx);
    world.server().slow_lists.store(true, Ordering::Relaxed);
    app.click(("local-files", 0_usize));
    app.click("upload");

    app.click("stop-preparing");
    world.server().release();
    app.wait();

    assert_eq!(world.server().transfers(), 0);
    assert!(!app.has("stop-preparing"));
}

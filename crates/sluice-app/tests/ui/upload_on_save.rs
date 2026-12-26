//! Upload on save: what goes up by itself, what stays, and what the status bar says.

use std::{fs, sync::atomic::Ordering, time::Duration};

use crate::common::{self, App, World};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use serde_json::{Value, json};
use sluice_remote::Finish;

const WEB: (&str, usize) = ("server", 0);
/// The row of `index.html` on the server, below the folder.
const SERVER_INDEX: usize = 1;

fn change_server(world: &World, change: impl Fn(&mut Value)) {
    let mut servers: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    change(&mut servers[0]);
    world.seed("servers.json", &servers.to_string());
}

/// A linked server with upload on save and one file that is here and there.
fn saving() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("index.html", "<h1>old</h1>");
    change_server(&world, |server| server["upload_on_save"] = true.into());
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

/// Writes a file of the pair, reports it and lets the quiet pass.
fn save(world: &World, app: &mut App<'_>, name: &str, content: &str) {
    world.write_local(name, content);
    report(world, app, name);
}

fn report(world: &World, app: &mut App<'_>, name: &str) {
    world.watcher.saved(&world.site().join(name));
    app.settle();
    app.wait();
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn sent(world: &World) -> usize {
    world.server().copies.load(Ordering::Relaxed)
}

fn there(world: &World, path: &str) -> String {
    String::from_utf8(world.server().content(path)).unwrap()
}

#[gpui_kit::test]
fn a_saved_file_goes_up_by_itself(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    assert_eq!(world.watcher.watching(), [world.site()]);
    assert!(label(&mut app, "save-toggle").starts_with("Beim Speichern: an"));
    assert_eq!(sent(&world), 0, "connecting sends nothing");

    save(&world, &mut app, "index.html", "<h1>new</h1>");

    assert_eq!(there(&world, "/srv/index.html"), "<h1>new</h1>");
    assert_eq!(label(&mut app, "save-news"), "index.html hochgeladen");
    assert!(!app.has("close-queue"), "the list stays closed");
    app.cx.executor().advance_clock(Duration::from_secs(6));
    app.settle();
    assert!(!app.has("save-news"));
}

#[gpui_kit::test]
fn the_list_of_this_pc_is_read_again_after_a_save_went_up(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);

    save(&world, &mut app, "new.txt", "fresh");
    app.wait();

    let rows = app.count("local-files");
    let listed = (0..rows).any(|row| label(&mut app, ("local-files", row)).contains("new.txt"));
    assert!(listed, "a stale list would call what just went up older");
}

#[gpui_kit::test]
fn a_file_saved_again_goes_up_again(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);

    save(&world, &mut app, "index.html", "one");
    save(&world, &mut app, "index.html", "two");

    assert_eq!(there(&world, "/srv/index.html"), "two");
    assert_eq!(sent(&world), 2);
}

#[gpui_kit::test]
fn a_server_that_forgets_times_takes_the_next_save_too(cx: &mut TestAppContext) {
    let world = saving();
    world.server().forgets_times.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);

    save(&world, &mut app, "index.html", "one");
    save(&world, &mut app, "index.html", "second");

    assert_eq!(there(&world, "/srv/index.html"), "second");
    assert!(!app.has("save-differences"));
}

#[gpui_kit::test]
fn a_file_changed_on_the_server_is_not_replaced(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    world.server().touch_later("/srv/index.html");

    save(&world, &mut app, "index.html", "mine");

    assert_eq!(sent(&world), 0);
    assert_eq!(
        label(&mut app, "save-news"),
        "index.html nicht hochgeladen, auf dem Server neuer"
    );
    save(&world, &mut app, "index.html", "mine again");
    assert_eq!(sent(&world), 0, "a second save changes nothing about it");
    app.click("save-differences");
    assert!(app.has("diff-close"));
}

#[gpui_kit::test]
fn several_files_that_stayed_lead_to_the_comparison(cx: &mut TestAppContext) {
    let world = saving();
    world.write_local(".htaccess", "old");
    world.server().add_file("/srv/a.txt");
    world.server().add_file("/srv/b.txt");
    let mut app = connected(&world, cx);

    world.write_local("a.txt", "a");
    save(&world, &mut app, "b.txt", "b");
    report(&world, &mut app, "a.txt");

    assert_eq!(sent(&world), 0);
    assert_eq!(
        label(&mut app, "save-news"),
        "2 Dateien nicht hochgeladen, auf dem Server schon vorhanden"
    );
    app.click("save-compare");
    assert!(app.has("compare-upload"));
}

#[gpui_kit::test]
fn a_new_file_goes_up_with_the_folders_it_needs(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    fs::create_dir_all(world.site().join("css").join("deep")).unwrap();
    world.write_local("css/deep/site.css", "body {}");

    // A folder that was moved in is reported by itself only.
    world.watcher.appeared(&world.site().join("css"));
    app.settle();
    app.wait();

    assert_eq!(there(&world, "/srv/css/deep/site.css"), "body {}");
}

#[gpui_kit::test]
fn ignored_untouched_and_removed_files_stay_here(cx: &mut TestAppContext) {
    let world = saving();
    world.write_local("kept.txt", "kept");
    let mut app = connected(&world, cx);

    save(&world, &mut app, ".env", "secret");
    report(&world, &mut app, "kept.txt");
    report(&world, &mut app, "never-there.txt");

    assert_eq!(sent(&world), 0);
    assert!(!app.has("save-news"));
}

#[gpui_kit::test]
fn a_download_does_not_go_back_up(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    app.click(("remote-files", SERVER_INDEX));
    app.click("download");
    // The download replaces a local file, which asks first.
    if app.has("dialog-confirm") {
        app.click("dialog-confirm");
    }
    app.wait();

    report(&world, &mut app, "index.html");

    assert_eq!(sent(&world), 0);
    assert!(!app.has("save-news"));
}

#[gpui_kit::test]
fn more_than_fifty_files_send_nothing(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    for number in 0..51 {
        let name = format!("file{number}.txt");
        world.write_local(&name, "x");
        world.watcher.saved(&world.site().join(name));
    }
    app.settle();
    app.wait();

    assert_eq!(sent(&world), 0);
    assert_eq!(
        label(&mut app, "save-news"),
        "51 Dateien geändert, nichts hochgeladen"
    );
    app.click("save-compare");
    assert!(app.has("compare-upload"));
    assert!(!app.has("save-news"), "the notice has been taken up");
}

#[gpui_kit::test]
fn lost_reports_send_nothing(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    world.write_local("index.html", "new");

    world.watcher.lost(&world.site());
    app.settle();
    app.wait();

    assert_eq!(sent(&world), 0);
    assert_eq!(
        label(&mut app, "save-news"),
        "Änderungen übersehen, nichts hochgeladen"
    );
}

#[gpui_kit::test]
fn what_is_saved_during_a_pause_stays(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    app.click("save-toggle");
    assert!(label(&mut app, "save-toggle").starts_with("Beim Speichern: pausiert"));

    save(&world, &mut app, "index.html", "during");
    app.click("save-toggle");
    app.wait();
    assert_eq!(sent(&world), 0);

    save(&world, &mut app, "index.html", "after the pause");
    assert_eq!(there(&world, "/srv/index.html"), "after the pause");
}

#[gpui_kit::test]
fn a_missing_folder_stops_it_until_the_next_connection(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    let file = world.site().join("index.html");
    fs::remove_dir_all(world.site()).unwrap();

    world.watcher.saved(&file);
    app.settle();
    app.wait();

    let said = label(&mut app, "save-off");
    assert!(
        said.starts_with("Beim Speichern: aus, der Ordner"),
        "{said}"
    );
    assert!(said.ends_with("fehlt"), "{said}");
    assert!(!app.has("save-toggle"));
}

#[gpui_kit::test]
fn closing_the_tab_ends_the_watching(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);

    app.press("ctrl-w");

    assert_eq!(world.watcher.watching().len(), 0);
    assert!(!app.has("save-toggle"));
}

#[gpui_kit::test]
fn a_change_on_the_server_at_the_last_moment_is_noticed(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    world.server().held.store(true, Ordering::Relaxed);
    save(&world, &mut app, "index.html", "mine");

    world.server().touch_later("/srv/index.html");
    world.server().release();
    app.wait();

    assert_eq!(sent(&world), 0);
    assert!(app.has("close-queue"), "a failure shows the list");
}

#[gpui_kit::test]
fn a_save_while_its_upload_runs_goes_up_afterwards(cx: &mut TestAppContext) {
    let world = saving();
    let mut app = connected(&world, cx);
    world.server().held.store(true, Ordering::Relaxed);
    save(&world, &mut app, "index.html", "one");
    save(&world, &mut app, "index.html", "second");

    world.server().held.store(false, Ordering::Relaxed);
    world.server().release();
    app.wait();
    app.wait();

    assert_eq!(there(&world, "/srv/index.html"), "second");
    assert!(!app.has("save-differences"));
}

#[gpui_kit::test]
fn writing_directly_is_asked_once_for_a_file(cx: &mut TestAppContext) {
    let world = saving();
    world.server().direct_only.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);
    save(&world, &mut app, "index.html", "one");
    app.click("dialog-confirm");
    app.wait();
    assert_eq!(there(&world, "/srv/index.html"), "one");

    save(&world, &mut app, "index.html", "second");

    assert!(!app.has("dialog-confirm"));
    assert_eq!(there(&world, "/srv/index.html"), "second");
}

/// The saving server, whose command `Bauen` follows uploads.
fn building() -> World {
    let world = saving();
    change_server(&world, |server| {
        server["commands"] = json!([{"id": "build", "name": "Bauen", "line": "make"}]);
        server["after_upload"] = "build".into();
    });
    world
}

#[gpui_kit::test]
fn the_command_after_upload_follows_a_save(cx: &mut TestAppContext) {
    let world = building();
    let mut app = connected(&world, cx);

    save(&world, &mut app, "index.html", "new");
    app.wait();

    assert_eq!(world.server().runs.count(), 1);
    world.server().runs.end(0, Finish::Code(0));
}

#[gpui_kit::test]
fn a_file_that_stayed_keeps_the_command_back(cx: &mut TestAppContext) {
    let world = building();
    world.server().add_file("/srv/taken.txt");
    let mut app = connected(&world, cx);
    world.write_local("taken.txt", "x");
    world.watcher.saved(&world.site().join("taken.txt"));

    save(&world, &mut app, "index.html", "new");
    app.wait();

    assert_eq!(sent(&world), 1);
    assert_eq!(world.server().runs.count(), 0);
    assert_eq!(
        label(&mut app, "after-upload"),
        "Nicht ausgeführt, 1 Datei fehlt"
    );
}

#[gpui_kit::test]
fn the_status_bar_of_a_narrow_window_keeps_its_buttons_apart(cx: &mut TestAppContext) {
    let world = building();
    world.server().add_file("/srv/taken.txt");
    let mut app = connected(&world, cx);
    app.resize(1100., 760.);
    world.write_local("taken.txt", "x");
    world.watcher.saved(&world.site().join("taken.txt"));
    save(&world, &mut app, "index.html", "new");
    app.wait();

    let (button, next) = app.cx.update(|window, _| {
        let button = window.find("save-differences").bounds();
        (button.right(), window.find("after-upload").bounds().left())
    });

    assert!(button <= next, "{button:?} reaches into {next:?}");
}

fn saved_tick(world: &World) -> Value {
    let servers: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["upload_on_save"].clone()
}

#[gpui_kit::test]
fn the_form_turns_it_on_and_a_live_server_ends_it_at_once(cx: &mut TestAppContext) {
    let world = saving();
    change_server(&world, |server| server["upload_on_save"] = false.into());
    let mut app = connected(&world, cx);
    assert_eq!(world.watcher.watching().len(), 0);

    app.click("nav-servers");
    app.scroll_form_down();
    app.click("upload-on-save");
    app.click("save");
    assert_eq!(saved_tick(&world), true);
    assert_eq!(world.watcher.watching(), [world.site()]);

    app.click("nav-servers");
    app.scroll_form(2000.);
    app.click("live-server");
    app.scroll_form_down();
    assert!(!app.offers("upload-on-save"));
    app.click("save");

    assert_eq!(world.watcher.watching().len(), 0);
    assert_eq!(saved_tick(&world), false);
}

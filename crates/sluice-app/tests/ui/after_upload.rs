//! The command after upload: when it runs by itself, when it only offers to, and what the
//! status bar says about it.

use std::{sync::atomic::Ordering, time::Duration};

use crate::common::{self, App, World};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use serde_json::{Value, json};
use sluice_remote::Finish;

const WEB: (&str, usize) = ("server", 0);
/// The row of `index.html` on the server, below the folder.
const SERVER_INDEX: usize = 1;

/// A linked server whose command `Bauen` follows uploads, with three files to send.
fn following() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    for name in ["a.txt", "b.txt", "c.txt"] {
        world.write_local(name, name);
    }
    change_server(&world, |server| {
        server["commands"] = json!([{"id": "build", "name": "Bauen", "line": "make"}]);
        server["after_upload"] = "build".into();
    });
    world
}

fn change_server(world: &World, change: impl Fn(&mut Value)) {
    let mut servers: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    change(&mut servers[0]);
    world.seed("servers.json", &servers.to_string());
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

/// Uploads what is new and lets the quiet second pass.
fn upload_all(app: &mut App<'_>) {
    app.click("upload-all");
    app.wait();
}

fn refuse(world: &World, name: &str) {
    world.server().refused.lock().unwrap().insert(name.into());
}

fn allow_all(world: &World) {
    world.server().refused.lock().unwrap().clear();
}

/// Starts every failed transfer of the list again.
fn retry_failed(app: &mut App<'_>) {
    for id in 1..=3_usize {
        if app.has(("retry-transfer", id)) {
            app.click(("retry-transfer", id));
        }
    }
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn end(world: &World, app: &mut App<'_>, run: usize, finish: Finish) {
    world.server().runs.end(run, finish);
    app.wait();
}

#[gpui_kit::test]
fn three_uploads_lead_to_one_run_after_a_quiet_second(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);
    let runs = &world.server().runs;

    app.click("upload-all");
    assert_eq!(world.server().copies.load(Ordering::Relaxed), 3);
    assert_eq!(runs.count(), 0, "it waits for the quiet");
    app.wait();

    assert_eq!(runs.count(), 1);
    assert_eq!(runs.asked(0), ("make".to_owned(), Some("/srv".to_owned())));
    assert!(label(&mut app, "after-state").starts_with("„Bauen“ läuft …"));
    assert!(!app.has("run-stop"), "the output stays closed");

    end(&world, &mut app, 0, Finish::Code(0));
    assert!(label(&mut app, "after-state").starts_with("„Bauen“ fertig"));
    assert!(!app.has("run-stop"));

    app.cx.executor().advance_clock(Duration::from_secs(6));
    app.settle();
    assert!(!app.has("after-state"));
    assert_eq!(runs.count(), 1);
}

#[gpui_kit::test]
fn a_missing_file_stops_it_and_the_status_bar_offers_it_anyway(cx: &mut TestAppContext) {
    let world = following();
    refuse(&world, "b.txt");
    let mut app = connected(&world, cx);

    upload_all(&mut app);

    assert_eq!(world.server().runs.count(), 0);
    assert_eq!(
        label(&mut app, "after-upload"),
        "Nicht ausgeführt, 1 Datei fehlt"
    );
    app.click("after-run");
    assert_eq!(world.server().runs.count(), 1);
    assert!(app.has("after-state"));
}

#[gpui_kit::test]
fn it_runs_once_the_rest_has_arrived(cx: &mut TestAppContext) {
    let world = following();
    refuse(&world, "b.txt");
    refuse(&world, "c.txt");
    let mut app = connected(&world, cx);
    upload_all(&mut app);
    assert_eq!(
        label(&mut app, "after-upload"),
        "Nicht ausgeführt, 2 Dateien fehlen"
    );

    allow_all(&world);
    retry_failed(&mut app);
    app.wait();

    assert_eq!(world.server().runs.count(), 1);
    assert!(!app.has("after-upload"));
}

#[gpui_kit::test]
fn uploads_during_a_run_lead_to_one_more_afterwards(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);
    upload_all(&mut app);

    for name in ["d.txt", "e.txt"] {
        world.write_local(name, name);
        app.click("refresh");
        upload_all(&mut app);
    }
    assert_eq!(world.server().copies.load(Ordering::Relaxed), 5);
    assert_eq!(world.server().runs.count(), 1, "it still runs");

    end(&world, &mut app, 0, Finish::Code(0));
    app.wait();
    assert_eq!(world.server().runs.count(), 2);

    end(&world, &mut app, 1, Finish::Code(0));
    app.wait();
    assert_eq!(world.server().runs.count(), 2);
}

#[gpui_kit::test]
fn a_download_runs_nothing(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);

    app.click(("remote-files", SERVER_INDEX));
    app.click("download");
    app.wait();

    assert!(world.site().join("index.html").exists());
    assert_eq!(world.server().runs.count(), 0);
    assert!(!app.has("after-upload"));
}

#[gpui_kit::test]
fn saving_in_the_editor_runs_nothing(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);

    app.click(("remote-files", SERVER_INDEX));
    app.press("f4");
    app.cx.update(|window, cx| window.input("changed", cx));
    app.settle();
    app.press("ctrl-s");
    app.wait();
    app.wait();

    assert!(
        world
            .server()
            .content("/srv/index.html")
            .starts_with(b"changed")
    );
    assert_eq!(world.server().runs.count(), 0);
}

#[gpui_kit::test]
fn on_a_live_server_only_the_button_runs_it(cx: &mut TestAppContext) {
    let world = following();
    change_server(&world, |server| server["production"] = true.into());
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.click("dialog-confirm");
    app.wait();

    assert_eq!(world.server().runs.count(), 0, "never by itself");
    assert_eq!(label(&mut app, "after-upload"), "Alles hochgeladen");
    assert_eq!(label(&mut app, "after-run"), "„Bauen“ ausführen");
    app.click("after-run");
    assert!(!app.has("dialog-confirm"), "the click was the confirmation");
    assert_eq!(world.server().runs.count(), 1);
}

#[gpui_kit::test]
fn starting_it_by_hand_takes_the_offer_back(cx: &mut TestAppContext) {
    let world = following();
    refuse(&world, "b.txt");
    let mut app = connected(&world, cx);
    upload_all(&mut app);

    app.click("menu-server");
    app.choose("Bauen");

    assert_eq!(world.server().runs.count(), 1);
    assert!(!app.has("after-upload"));
}

#[gpui_kit::test]
fn only_a_failure_opens_the_output(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);
    upload_all(&mut app);
    app.click("close-queue");

    world.server().runs.warn(0, "broken\n");
    end(&world, &mut app, 0, Finish::Code(2));

    assert!(label(&mut app, "after-state").starts_with("„Bauen“ fehlgeschlagen"));
    assert_eq!(label(&mut app, "run-state"), "Fehler, Code 2");
}

#[gpui_kit::test]
fn a_click_on_the_word_shows_the_output(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);
    upload_all(&mut app);
    assert!(!app.has("run-stop"));

    app.click("after-state");

    assert!(app.has("run-stop"));
}

#[gpui_kit::test]
fn a_stopped_run_says_nothing_more(cx: &mut TestAppContext) {
    let world = following();
    let mut app = connected(&world, cx);
    upload_all(&mut app);
    app.click("after-state");

    app.click("run-stop");
    end(&world, &mut app, 0, Finish::Signal("TERM".into()));

    assert!(!app.has("after-state"));
}

#[gpui_kit::test]
fn the_form_chooses_the_command_and_forgets_a_removed_one(cx: &mut TestAppContext) {
    let world = following();
    change_server(&world, |server| {
        server.as_object_mut().unwrap().remove("after_upload");
    });
    let saved = |world: &World| -> Value {
        let servers: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
        servers[0]["after_upload"].clone()
    };
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.scroll_form_down();

    app.click("after-choice");
    app.press("down");
    app.press("enter");
    app.click("save");
    assert_eq!(saved(&world), "build");

    app.scroll_form_down();
    app.click("command-remove");
    app.click("save");
    assert_eq!(saved(&world), Value::Null);
}

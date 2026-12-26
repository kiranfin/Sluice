//! Server commands: starting them, what the output tab says and what they are never written
//! to.

use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex, atomic::Ordering},
    time::Duration,
};

use crate::common::{self, App, World};
use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use serde_json::{Value, json};
use sluice_remote::Finish;

const WEB: (&str, usize) = ("server", 0);
/// The first row of the output is the command itself.
const FIRST: (&str, usize) = ("output-line", 1);

/// A linked server with two commands, the second with a folder of its own.
fn commanding() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    change_server(&world, |server| {
        server["commands"] = json!([
            {"id": "build", "name": "Bauen", "line": "echo GEHEIME-ZEILE"},
            {"id": "cache", "name": "Cache leeren", "line": "rm -r x", "folder": "/srv/app"},
        ]);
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

/// Starts a command from the menu "Server".
fn run(app: &mut App<'_>, name: &str) {
    app.click("menu-server");
    app.choose(name);
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

/// Everything written to the log while the guard lives.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The files below `folder` that contain `text`.
fn files_with(folder: &Path, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_with(&path, text));
        } else if String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(text) {
            found.push(path.display().to_string());
        }
    }
    found
}

#[gpui_kit::test]
fn a_command_runs_is_stopped_and_runs_again(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    let runs = &world.server().runs;

    run(&mut app, "Bauen");
    let asked = ("echo GEHEIME-ZEILE".to_owned(), Some("/srv".to_owned()));
    assert_eq!(runs.asked(0), asked);
    assert_eq!(label(&mut app, "run-state"), "Läuft seit 0 s");
    assert_eq!(label(&mut app, FIRST), "Läuft, noch keine Ausgabe.");

    runs.write(0, "built\n");
    runs.warn(0, "careful\n");
    app.wait();
    assert_eq!(label(&mut app, FIRST), "built");
    assert_eq!(
        label(&mut app, ("output-line", 2_usize)),
        "Fehlerausgabe: careful"
    );

    app.click("run-stop");
    assert_eq!(runs.stops(0), 1);
    assert_eq!(label(&mut app, "run-state"), "Wird gestoppt …");
    runs.end(0, Finish::Signal("TERM".into()));
    app.wait();
    assert_eq!(label(&mut app, "run-state"), "Gestoppt");

    app.click("run-again");
    assert_eq!(runs.asked(1), asked);
    runs.end(1, Finish::Code(0));
    app.wait();
    assert_eq!(label(&mut app, "run-state"), "Fertig in 0 s");
    assert_eq!(
        label(&mut app, FIRST),
        "Fertig. Der Befehl hat nichts ausgegeben."
    );
}

#[gpui_kit::test]
fn the_output_is_copied_but_written_to_no_file_and_no_log(cx: &mut TestAppContext) {
    let log = Log::default();
    let into = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || into.clone())
        .finish();
    let _logging = tracing::subscriber::set_default(subscriber);
    let world = commanding();
    let mut app = connected(&world, cx);

    run(&mut app, "Bauen");
    world.server().runs.write(0, "GEHEIME-AUSGABE\n");
    world.server().runs.end(0, Finish::Code(2));
    app.wait();
    app.click("run-copy");
    app.click("close-queue");
    app.wait();

    let copied = app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("GEHEIME-AUSGABE"));
    assert_eq!(
        files_with(&world.folder.0, "GEHEIME-AUSGABE"),
        Vec::<String>::new()
    );
    tracing::info!("the log is listened to");
    let log = String::from_utf8_lossy(&log.0.lock().unwrap()).into_owned();
    assert!(log.contains("the log is listened to"));
    assert!(!log.contains("GEHEIME-AUSGABE") && !log.contains("GEHEIME-ZEILE"));
}

#[gpui_kit::test]
fn each_way_a_command_can_fail_is_told_in_words(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    let cases = [
        (Finish::Code(7), "Fehler, Code 7", None),
        (Finish::Signal("KILL".into()), "Fehler, Signal KILL", None),
        (
            Finish::NoFolder,
            "Nicht ausgeführt",
            Some("Den Ordner /srv"),
        ),
        (
            Finish::NoCommands,
            "Nicht ausgeführt",
            Some("Dieser Zugang führt keine Befehle aus."),
        ),
        (
            Finish::Lost,
            "Verbindung verloren",
            Some("Die Verbindung ist weg."),
        ),
        (
            Finish::Unknown,
            "Ende unbekannt",
            Some("Der Server hat nicht gesagt"),
        ),
    ];

    for (index, (finish, state, note)) in cases.into_iter().enumerate() {
        run(&mut app, "Bauen");
        world.server().runs.end(index, finish);
        app.wait();
        assert_eq!(label(&mut app, "run-state"), state);
        match note {
            Some(note) => assert!(label(&mut app, FIRST).starts_with(note), "{state}"),
            None => assert!(!app.has(FIRST), "{state}"),
        }
    }

    world.server().runs.refused.store(true, Ordering::Relaxed);
    run(&mut app, "Bauen");
    app.wait();
    assert_eq!(label(&mut app, "run-state"), "Nicht ausgeführt");
    assert!(app.has(FIRST), "why it could not start");
}

#[gpui_kit::test]
fn a_stopped_command_without_an_end_may_still_run(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);

    run(&mut app, "Bauen");
    app.click("run-stop");
    world.server().runs.end(0, Finish::Unknown);
    app.wait();

    assert_eq!(label(&mut app, "run-state"), "Stoppen nicht bestätigt");
    assert!(label(&mut app, FIRST).ends_with("läuft vielleicht noch."));
}

#[gpui_kit::test]
fn the_same_command_does_not_run_twice_and_earlier_runs_stay(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    let runs = &world.server().runs;

    run(&mut app, "Bauen");
    run(&mut app, "Bauen");
    assert_eq!(runs.count(), 1);
    assert!(app.has("said"), "it says that it runs already");

    run(&mut app, "Cache leeren");
    assert_eq!(runs.asked(1).1.as_deref(), Some("/srv/app"));
    runs.write(0, "of the first\n");
    app.wait();
    assert_eq!(label(&mut app, FIRST), "Läuft, noch keine Ausgabe.");

    app.click("run-choose");
    let earlier = label(&mut app, "run-choose").replace("Cache leeren", "Bauen");
    app.choose(&earlier);
    assert_eq!(label(&mut app, FIRST), "of the first");
}

#[gpui_kit::test]
fn a_command_starts_from_the_search_while_connected(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = world.start(cx);
    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input("Bauen", cx));
    app.settle();
    assert_eq!(app.count("hit"), 0, "not connected yet");
    app.press("escape");
    assert!(!app.has("run-stop"), "nothing was started");

    app.click(WEB);
    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input("Bauen", cx));
    app.settle();
    app.press("enter");

    assert_eq!(world.server().runs.count(), 1);
    assert!(app.has("run-stop"));
}

#[gpui_kit::test]
fn a_live_server_asks_before_a_command(cx: &mut TestAppContext) {
    let world = commanding();
    change_server(&world, |server| server["production"] = true.into());
    let mut app = connected(&world, cx);

    run(&mut app, "Cache leeren");
    assert_eq!(
        label(&mut app, "dialog-title"),
        "„Cache leeren“ auf web ausführen?, Live-Server"
    );
    app.press("escape");
    app.wait();
    assert!(!app.has("dialog-confirm"));
    assert_eq!(world.server().runs.count(), 0, "Escape runs nothing");

    run(&mut app, "Cache leeren");
    app.click("dialog-confirm");
    assert_eq!(world.server().runs.count(), 1);
}

#[gpui_kit::test]
fn disconnecting_asks_while_a_command_runs_and_stops_it(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    run(&mut app, "Bauen");

    app.click("menu-server");
    app.choose("Verbindung trennen");
    app.click("dialog-cancel");
    assert_eq!(world.server().runs.stops(0), 0);

    app.click("menu-server");
    app.choose("Verbindung trennen");
    app.click("dialog-confirm");
    app.wait();

    assert_eq!(world.server().runs.stops(0), 1);
}

#[gpui_kit::test]
fn quitting_asks_stops_the_command_and_waits_for_its_end(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    run(&mut app, "Bauen");

    assert!(!app.cx.simulate_close());
    app.settle();
    app.click("dialog-confirm");
    assert_eq!(world.server().runs.stops(0), 1);
    assert!(!app.cx.simulate_close(), "it has not ended yet");
    world.server().runs.end(0, Finish::Signal("TERM".into()));
    app.wait();

    assert!(app.cx.simulate_close());
}

#[gpui_kit::test]
fn a_long_command_in_the_background_ends_with_a_message(cx: &mut TestAppContext) {
    let world = commanding();
    let mut app = connected(&world, cx);
    run(&mut app, "Bauen");

    app.cx.deactivate_window();
    app.cx.executor().advance_clock(Duration::from_secs(11));
    app.settle();
    world.server().runs.end(0, Finish::Code(1));
    app.wait();

    let shown = app.cx.shown_system_notifications();
    let texts: Vec<_> = shown
        .iter()
        .map(|one| (one.title.to_string(), one.body.to_string()))
        .collect();
    let expected = ("„Bauen“ ist fehlgeschlagen".to_owned(), "web".to_owned());
    assert_eq!(texts, [expected]);
}

#[gpui_kit::test]
fn the_form_saves_commands_and_keeps_them_for_another_protocol(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_two_servers();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.scroll_form_down();

    app.click("command-add");
    app.scroll_form_down();
    app.fill("command-name", "Bauen");
    app.click("save");
    let saved: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    assert!(
        saved[0]["commands"].as_array().is_none_or(Vec::is_empty),
        "no line yet"
    );

    app.scroll_form_down();
    app.fill("command-line", "  npm run build ");
    app.click("save");

    let saved: Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    let command = &saved[0]["commands"][0];
    assert_eq!(command["name"], "Bauen");
    assert_eq!(command["line"], "npm run build");
    assert_eq!(command["folder"], Value::Null);
}

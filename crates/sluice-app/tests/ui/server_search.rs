//! The search on the server: asking it, the hits as they arrive and where they lead.

use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_core::{EntryKind, LookIn};
use sluice_remote::{RemoteError, SearchEnd};

use crate::common::{self, App, PASSWORD, World};

const WEB: (&str, usize) = ("server", 0);
const OPEN: &str = "ctrl-shift-f";
const TEXT: &str = "search-text";
const CONTENTS: (&str, usize) = ("search-in", 1);
const NAMES: (&str, usize) = ("search-in", 0);

fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().add_file("/srv/assets/logo.png");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

/// Opens the search and asks for `text`.
fn search(app: &mut App<'_>, text: &'static str) {
    app.press(OPEN);
    app.fill(TEXT, text);
    app.press("enter");
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn facts(app: &mut App<'_>) -> String {
    label(app, "search-facts")
}

#[gpui_kit::test]
fn names_arrive_while_the_search_runs_and_can_be_stopped(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;

    app.press(OPEN);
    assert!(app.has("search-before"));
    app.fill(TEXT, "logo");
    app.press("enter");

    let (folder, question) = searches.asked(0);
    assert_eq!(folder, "/srv");
    assert_eq!(
        (question.text.as_str(), question.look_in),
        ("logo", LookIn::Names)
    );
    assert!(question.left_out.matches(".git"), "the list of the server");
    assert!(app.has("search-running"));

    searches.name(0, "/srv/assets/logo.png", EntryKind::File);
    app.wait();
    assert_eq!(label(&mut app, ("search-hit", 0_usize)), "assets/logo.png");
    assert!(facts(&mut app).starts_with("1 Treffer, sucht noch"));

    app.click("search-cancel");
    assert!(searches.let_go(0), "the server stops looking");
    assert!(facts(&mut app).starts_with("1 Treffer, abgebrochen"));
    assert!(!app.has("search-cancel"));
}

#[gpui_kit::test]
fn a_found_name_leads_to_its_folder_and_the_hits_stay(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;
    search(&mut app, "logo");
    searches.name(0, "/srv/assets/logo.png", EntryKind::File);
    searches.end(0, SearchEnd::Complete, 0);
    app.wait();

    app.click("search-close");
    assert!(!app.has("search-facts"));
    app.press(OPEN);
    assert_eq!(app.count("search-hit"), 1, "the result is still there");
    assert_eq!(searches.count(), 1);

    app.press("down");
    app.press("enter");
    app.wait();

    assert!(!app.has("search-facts"), "the search is closed");
    // The keys apply to the file that was found, and to it alone.
    app.press("ctrl-d");
    app.wait();
    let arrived: Vec<_> = std::fs::read_dir(world.site()).unwrap().collect();
    assert_eq!(arrived.len(), 1);
    assert!(world.site().join("logo.png").is_file());
}

#[gpui_kit::test]
fn a_found_line_opens_the_file_there(cx: &mut TestAppContext) {
    let world = world();
    world
        .server()
        .write("/srv/notes.txt", b"one\ntwo\nthree needle\nfour\n");
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;

    app.press(OPEN);
    app.click(CONTENTS);
    app.fill(TEXT, "needle");
    app.click("search-start");
    assert_eq!(searches.asked(0).1.look_in, LookIn::Contents);
    searches.line(0, "/srv/notes.txt", 3, "three needle");
    searches.end(0, SearchEnd::Complete, 2);
    app.wait();
    let said = facts(&mut app);
    for fact in [
        "1 Treffer in 1 Datei",
        "Dateien über 20 MB ausgelassen",
        "2 Ordner nicht lesbar",
    ] {
        assert!(said.contains(fact), "{said}");
    }

    // The first row names the file, the second is the line.
    app.click(("search-hit", 1_usize));
    app.wait();

    assert!(app.has("editor-save"));
    let position = label(&mut app, "editor-position");
    assert!(position.starts_with("Zeile 3, Spalte 1"), "{position}");
    app.press("escape");
    assert!(!app.has("editor-save"), "only the editor is closed");
    assert!(app.has(("search-hit", 1_usize)), "back on the hits");
}

#[gpui_kit::test]
fn what_cannot_be_shown_says_why(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;

    search(&mut app, "x");
    searches.end(0, SearchEnd::Complete, 0);
    app.wait();
    assert!(app.has("search-nothing"));

    app.press("enter");
    searches.end(1, SearchEnd::Failed(RemoteError::Disconnected), 0);
    app.wait();
    assert!(app.has("search-ended"));
    app.click("search-again");
    assert_eq!(searches.count(), 3);

    searches.name(2, "/srv/x", EntryKind::File);
    searches.end(2, SearchEnd::Full, 0);
    app.wait();
    assert!(facts(&mut app).starts_with("Bei 1.000 Treffern angehalten."));
}

#[gpui_kit::test]
fn a_login_without_commands_searches_names_only(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;

    app.press(OPEN);
    app.click(CONTENTS);
    app.fill(TEXT, "x");
    app.press("enter");
    searches.names_only(0);
    searches.end(0, SearchEnd::NeedsShell, 0);
    app.wait();

    assert!(app.has("search-names-only"));
    assert!(app.has("search-before"));
    app.click(CONTENTS);
    assert_eq!(searches.count(), 1, "contents are off");
    // Picking what is picked already still leads back to the text.
    app.click(NAMES);
    app.press("enter");
    assert_eq!(searches.asked(1).1.look_in, LookIn::Names);
}

#[gpui_kit::test]
fn over_ftp_only_names_are_offered(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed(
        "servers.json",
        r#"[{"id":"one","name":"web","protocol":"ftp","host":"web.test","port":21,
        "user":"deploy","remote_dir":"/srv"}]"#,
    );
    let secrets = &world.secrets.0;
    secrets
        .lock()
        .unwrap()
        .insert("one".into(), PASSWORD.into());
    let mut app = connected(&world, cx);

    app.press(OPEN);

    assert!(app.has("search-names-only"));
    app.click(CONTENTS);
    app.fill(TEXT, "x");
    app.press("enter");
    let asked = world.server().searches.asked(0).1;
    assert_eq!(asked.look_in, LookIn::Names);
}

#[gpui_kit::test]
fn closing_the_tab_ends_a_search_without_a_question(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let searches = &world.server().searches;
    search(&mut app, "logo");
    app.press("escape");
    assert!(!app.has("search-facts"));
    assert!(!searches.let_go(0), "it goes on while closed");

    app.press("ctrl-w");

    assert!(searches.let_go(0));
}

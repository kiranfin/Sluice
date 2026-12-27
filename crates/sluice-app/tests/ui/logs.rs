//! "Log ansehen": following files of the server, filtering and pausing them, and letting
//! them go.

use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_remote::Finish;

use crate::common::{self, App, World};

const WEB: (&str, usize) = ("server", 0);
const FOLLOW: &str = "Log ansehen";
/// Rows of the server column: the folder first, then the files by name.
const FOLDER: usize = 0;
const A: usize = 1;

fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    for name in ["a.log", "b.log", "c.log", "d.log"] {
        world.server().add_file(&format!("/srv/{name}"));
    }
    world.server().add_file("/srv/assets/logo.png");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

/// Follows the file in `row` through the menu of the right mouse button.
fn follow(app: &mut App<'_>, row: usize) {
    app.click(("remote-files", row));
    app.right_click(("remote-files", row));
    app.choose(FOLLOW);
    app.wait();
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

/// The rows of the log as a screen reader gets them.
fn rows(app: &mut App<'_>) -> Vec<String> {
    (0..app.count("output-line"))
        .map(|index| label(app, ("output-line", index)))
        .collect()
}

#[gpui_kit::test]
fn a_log_fills_and_is_narrowed_by_level_and_words(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;

    follow(&mut app, A);
    assert_eq!(follows.path(0), "/srv/a.log");
    assert_eq!(label(&mut app, "log-state"), "Läuft");
    assert_eq!(
        label(&mut app, "output-empty"),
        "Warte auf die erste Zeile …"
    );

    follows.write(0, "[error] boom\n  at x\n[warn] low\nfine\n");
    app.wait();
    assert_eq!(
        rows(&mut app),
        [
            "Fehler: [error] boom",
            "Fehler:   at x",
            "Warnung: [warn] low",
            "fine"
        ]
    );

    app.click(("log-levels", 2_usize));
    assert_eq!(rows(&mut app).len(), 2);
    app.click(("log-levels", 1_usize));
    assert_eq!(rows(&mut app).len(), 3);

    app.click(("log-levels", 0_usize));
    app.fill("log-filter", "boom");
    assert_eq!(rows(&mut app), ["Fehler: [error] boom"]);
    app.retype("log-filter", "nowhere");
    assert_eq!(
        label(&mut app, "output-empty"),
        "Keine Zeile passt zum Filter."
    );
}

#[gpui_kit::test]
fn a_paused_log_stands_still_and_copies_what_it_shows(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    follow(&mut app, A);
    follows.write(0, "one\n");
    app.wait();

    app.click("log-pause");
    follows.write(0, "two\nthree\n");
    app.wait();
    assert_eq!(rows(&mut app), ["one"]);
    assert_eq!(label(&mut app, "log-state"), "Angehalten, 2 neue Zeilen");
    app.click("log-copy");
    let copied = app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("one"));

    app.click("log-pause");
    assert_eq!(rows(&mut app), ["one", "two", "three"]);
}

#[gpui_kit::test]
fn ending_a_log_or_closing_its_tab_lets_the_file_go(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    follow(&mut app, A);
    assert!(!follows.let_go(0));

    app.click("log-end");
    assert!(follows.let_go(0));
    assert!(!app.has("dock-log"), "no tab without a log");

    follow(&mut app, A);
    app.press("ctrl-w");
    assert!(follows.let_go(1), "closed without a question");
}

#[gpui_kit::test]
fn three_logs_are_open_at_most_and_the_menu_chooses_one(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    for row in A..A + 3 {
        follow(&mut app, row);
    }

    follow(&mut app, A + 3);
    assert_eq!(follows.count(), 3, "the fourth is not followed");
    follows.write(0, "from a\n");
    app.wait();

    app.click("log-choose");
    app.choose("a.log, /srv");
    assert_eq!(rows(&mut app), ["from a"]);
    // One that is open is only shown again.
    follow(&mut app, A);
    assert_eq!(follows.count(), 3);
}

#[gpui_kit::test]
fn what_happens_to_the_file_is_told(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    follow(&mut app, A);

    follows.say(0, "sluice-missing\n");
    app.wait();
    assert_eq!(label(&mut app, "log-state"), "Nicht gefunden");
    assert!(label(&mut app, "output-empty").starts_with("/srv/a.log gibt es nicht."));

    follows.say(0, "tail: '/srv/a.log' has appeared;  following new file\n");
    follows.write(0, "back\n");
    app.wait();
    assert_eq!(label(&mut app, "log-state"), "Läuft");
    assert_eq!(
        rows(&mut app),
        [
            "Die Datei gibt es noch nicht.",
            "Die Datei ist jetzt da.",
            "back"
        ]
    );
}

#[gpui_kit::test]
fn a_file_that_may_not_be_read_says_so(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    follow(&mut app, A);

    follows.say(0, "sluice-denied\n");
    follows.end(0, Finish::Code(0));
    app.wait();

    assert_eq!(label(&mut app, "log-state"), "Nicht lesbar");
    assert_eq!(
        label(&mut app, "output-empty"),
        "Du darfst a.log nicht lesen."
    );
    assert!(!app.has("log-again") && !app.has("log-pause"));
}

#[gpui_kit::test]
fn an_interrupted_log_is_followed_again_on_request(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    follow(&mut app, A);
    follows.write(0, "one\n");
    follows.end(0, Finish::Lost);
    app.wait();
    assert_eq!(label(&mut app, "log-state"), "Unterbrochen");

    app.click("log-again");
    follows.write(1, "one\n");
    app.wait();

    assert_eq!(follows.path(1), "/srv/a.log");
    assert_eq!(label(&mut app, "log-state"), "Läuft");
    assert_eq!(rows(&mut app).len(), 3);
}

#[gpui_kit::test]
fn folders_and_pictures_have_no_log(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let offered = |app: &mut App<'_>| {
        app.cx.update(|window, _| {
            let menu = window.within("popup-menu");
            menu.try_find_by_label(FOLLOW).is_some()
        })
    };

    app.right_click(("remote-files", FOLDER));
    assert!(!offered(&mut app));
    app.press("escape");

    app.double_click(("remote-files", FOLDER));
    app.right_click(("remote-files", 0_usize));
    assert!(!offered(&mut app));
}

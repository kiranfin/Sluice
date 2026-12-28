//! Moving within a side: by dropping on a folder or through the menu, and taking it back.

use std::{fs, path::PathBuf, time::Duration};

use crate::{
    common::{self, App, World, name_of},
    editor::input,
    helpers::names,
};
use gpui_kit::{
    ElementId, Modifiers, MouseButton, Pixels, Point, TestAppContext, test::TestWindowExt as _,
};

/// Rows of both sides in [`world`]: the folder first, then by name.
const ASSETS: usize = 0;
const A: usize = 1;
const B: usize = 2;

/// A linked pair with the folder `assets` and the files `a.txt` and `b.txt` on this PC.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    for name in ["a.txt", "b.txt"] {
        world.write_local(name, name);
    }
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn here(world: &World, name: &str) -> PathBuf {
    world.site().join(name)
}

fn said(app: &mut App<'_>) -> String {
    app.cx
        .update(|window, _| window.find("said").label().unwrap_or_default().to_owned())
}

fn onto_assets(app: &mut App<'_>, list: &'static str, row: usize) {
    app.drag(name_of(list, row), (list, ASSETS));
}

#[gpui_kit::test]
fn a_file_dropped_on_a_folder_moves_there_and_can_be_taken_back(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    onto_assets(&mut app, "local-files", A);

    assert!(here(&world, "assets/a.txt").exists());
    assert!(!here(&world, "a.txt").exists());
    assert_eq!(names(&mut app, "local-files"), ["assets", "b.txt"]);
    assert_eq!(said(&mut app), "a.txt nach assets verschoben");

    app.click("said-undo");

    assert!(here(&world, "a.txt").exists());
    assert!(!here(&world, "assets/a.txt").exists());
    assert_eq!(said(&mut app), "Zurückgeholt");
    assert!(!app.has("said-undo"), "once is enough");
}

#[gpui_kit::test]
fn taking_it_back_is_offered_for_ten_seconds(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    onto_assets(&mut app, "local-files", A);

    app.cx.executor().advance_clock(Duration::from_secs(9));
    app.settle();
    assert!(app.has("said-undo"));

    app.cx.executor().advance_clock(Duration::from_secs(2));
    app.settle();
    assert!(!app.has("said"));
}

#[gpui_kit::test]
fn a_taken_name_stays_and_taking_back_replaces_nothing(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("assets/a.txt", "old");
    let mut app = connected(&world, cx);
    app.click(("local-files", A));
    app.click_with(("local-files", B), Modifiers::shift());

    onto_assets(&mut app, "local-files", B);

    assert_eq!(
        fs::read_to_string(here(&world, "assets/a.txt")).unwrap(),
        "old"
    );
    assert!(here(&world, "a.txt").exists());
    assert!(here(&world, "assets/b.txt").exists());
    assert!(app.has("close-note"), "what stayed is said");
    assert_eq!(said(&mut app), "b.txt nach assets verschoben");

    world.write_local("b.txt", "new");
    app.click("said-undo");

    assert_eq!(fs::read_to_string(here(&world, "b.txt")).unwrap(), "new");
    assert!(here(&world, "assets/b.txt").exists());
    assert!(app.has("close-note"));
}

#[gpui_kit::test]
fn a_server_file_moves_and_what_is_edited_follows(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    let mut app = connected(&world, cx);
    app.click(("remote-files", 1_usize));
    app.press("f4");
    let copy = world.editor.0.lock().unwrap().last().unwrap().0.clone();

    onto_assets(&mut app, "remote-files", 1);

    assert!(world.server().node("/srv/index.html").is_none());
    assert!(world.server().node("/srv/assets/index.html").is_some());

    fs::write(&copy, "changed").unwrap();
    app.wait();
    app.wait();

    assert_eq!(world.server().content("/srv/assets/index.html"), b"changed");
    assert!(world.server().node("/srv/index.html").is_none());
}

#[gpui_kit::test]
fn a_live_server_asks_before_anything_moves(cx: &mut TestAppContext) {
    let world = world();
    let servers = world.saved("servers.json");
    let live = servers.replace("\"name\":\"web\"", "\"name\":\"web\",\"production\":true");
    world.seed("servers.json", &live);
    let mut app = connected(&world, cx);

    onto_assets(&mut app, "remote-files", 1);
    assert!(app.has("dialog-live"));
    app.click("dialog-cancel");
    assert!(world.server().node("/srv/index.html").is_some());

    onto_assets(&mut app, "remote-files", 1);
    app.click("dialog-confirm");

    assert!(world.server().node("/srv/assets/index.html").is_some());
}

/// Selects `row` of this PC and asks to move it through its menu.
fn ask_for_the_folder(app: &mut App<'_>, row: usize) {
    app.click(("local-files", row));
    app.right_click(("local-files", row));
    app.choose("Verschieben …");
}

#[gpui_kit::test]
fn the_menu_moves_into_a_typed_folder_without_a_drag(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    ask_for_the_folder(&mut app, A);
    // The keyboard is in the field, and what is typed replaces the folder on screen.
    input(&mut app, "assets");
    app.press("enter");

    assert!(here(&world, "assets/a.txt").exists());

    ask_for_the_folder(&mut app, 1);
    app.retype("move-target", "nowhere");
    app.press("enter");

    assert!(app.has("dialog-title"), "there is no such folder");
    assert!(here(&world, "b.txt").exists());
}

#[gpui_kit::test]
fn a_folder_does_not_go_into_itself(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.drag(name_of("local-files", ASSETS), ("local-files", ASSETS));
    assert!(!app.has("said"));
    assert!(!app.has("close-note"));

    ask_for_the_folder(&mut app, ASSETS);
    app.retype("move-target", "assets");
    app.press("enter");

    assert!(app.has("close-note"));
    assert!(here(&world, "assets").is_dir());
}

fn center(app: &mut App<'_>, id: impl Into<ElementId>) -> Point<Pixels> {
    let id = id.into();
    app.cx.update(|window, _| window.find(id).bounds().center())
}

/// Picks up row `A` of this PC and rests on the folder until it opens.
fn rest_on_assets(app: &mut App<'_>) -> Point<Pixels> {
    let from = center(app, name_of("local-files", A));
    let to = center(app, ("local-files", ASSETS));
    let none = Modifiers::none();
    app.cx.simulate_mouse_down(from, MouseButton::Left, none);
    app.settle();
    for at in [from + (to - from) * 0.5, to, to] {
        app.cx.simulate_mouse_move(at, MouseButton::Left, none);
        app.settle();
    }
    app.cx.executor().advance_clock(Duration::from_millis(700));
    app.settle();
    to
}

#[gpui_kit::test]
fn a_folder_opens_under_a_resting_drag_and_escape_goes_back(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("assets/logo.txt", "x");
    let mut app = connected(&world, cx);

    let at = rest_on_assets(&mut app);
    assert_eq!(names(&mut app, "local-files"), ["logo.txt"]);

    app.press("escape");

    assert_eq!(names(&mut app, "local-files"), ["assets", "a.txt", "b.txt"]);
    app.cx
        .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    app.settle();
    assert!(here(&world, "a.txt").exists(), "the drag has ended");
}

#[gpui_kit::test]
fn what_is_let_go_in_an_opened_folder_moves_there(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    let at = rest_on_assets(&mut app);
    app.cx
        .simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    app.settle();
    app.cx
        .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    app.settle();

    assert!(here(&world, "assets/a.txt").exists());
    assert_eq!(names(&mut app, "local-files"), ["a.txt"]);
    app.press("alt-left");
    assert_eq!(names(&mut app, "local-files"), ["assets", "b.txt"]);
}

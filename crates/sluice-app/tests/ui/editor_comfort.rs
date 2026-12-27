//! Searching and replacing, going to a line, the file type, line breaks and the way to another
//! program.

use std::sync::atomic::Ordering;

use gpui_kit::{
    Modifiers, ScrollDelta, ScrollEvent, TestAppContext, point, px, test::TestWindowExt as _,
};

use crate::common::{App, World};
use crate::editor::{CONF, REMOTE, connected, edit, input, launches, retype_all, world};

const TEXT: &[u8] = b"listen 80;\nlisten 81;\nlisten 82;\n";
const OUTSIDE: &str = "Mit externem Programm bearbeiten";

fn opened<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = connected(world, cx);
    edit(&mut app, CONF);
    app
}

/// What the server has after a save.
fn saved(app: &mut App, world: &World) -> String {
    app.press("ctrl-s");
    String::from_utf8(world.server().content(REMOTE)).unwrap()
}

/// What the element `id` is called, which says what it shows.
fn name(app: &mut App, id: &'static str) -> String {
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

/// Searches for `query` and leaves the keyboard in the field of the replacement.
fn search_to_replace(app: &mut App, query: &str, replacement: &str) {
    app.press("ctrl-f");
    input(app, query);
    app.press("ctrl-h");
    input(app, replacement);
}

#[gpui_kit::test]
fn replacing_all_hits_is_one_step_to_undo(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    search_to_replace(&mut app, "LISTEN", "port");
    assert_eq!(name(&mut app, "editor-hits"), "1 von 3");
    app.click("editor-replace-all");
    assert_eq!(name(&mut app, "editor-hits"), "Nichts gefunden");
    assert_eq!(saved(&mut app, &world), "port 80;\nport 81;\nport 82;\n");

    app.click("editor-undo");
    assert_eq!(saved(&mut app, &world).as_bytes(), TEXT);
    app.click("editor-redo");
    assert_eq!(saved(&mut app, &world), "port 80;\nport 81;\nport 82;\n");
}

#[gpui_kit::test]
fn enter_walks_through_the_hits_and_replaces_the_marked_one(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.press("ctrl-f");
    input(&mut app, "listen");
    app.press("enter");
    app.press("enter");
    assert_eq!(name(&mut app, "editor-hits"), "3 von 3");
    app.press("shift-enter");
    assert_eq!(name(&mut app, "editor-hits"), "2 von 3");
    app.press("ctrl-h");
    input(&mut app, "port");
    app.press("enter");

    assert_eq!(
        saved(&mut app, &world),
        "listen 80;\nport 81;\nlisten 82;\n"
    );
}

#[gpui_kit::test]
fn what_is_marked_in_the_text_is_searched_for(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.press("ctrl-home");
    app.press("shift-end");
    app.press("ctrl-h");
    input(&mut app, "x");
    app.press("enter");

    assert_eq!(saved(&mut app, &world), "x\nlisten 81;\nlisten 82;\n");
}

#[gpui_kit::test]
fn escape_closes_the_search_before_the_editor(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.press("ctrl-f");
    assert!(app.has("editor-next"));
    app.press("escape");

    assert!(!app.has("editor-next"));
    assert!(app.has("editor-save"), "the editor is still there");
    app.press("ctrl-home");
    input(&mut app, "#");
    assert!(app.has("editor-unsaved"), "the text has the keyboard again");
    app.click("editor-find");
    assert!(app.has("editor-next"));
    app.click("editor-find");
    assert!(!app.has("editor-next"));
}

#[gpui_kit::test]
fn a_line_is_gone_to_by_its_number(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.press("ctrl-g");
    input(&mut app, "3");
    app.press("enter");
    assert!(!app.has("editor-jump"));
    input(&mut app, "#");
    app.click("editor-position");
    input(&mut app, "99");
    app.click("editor-go");
    input(&mut app, "ende");

    let expected = "listen 80;\nlisten 81;\n#listen 82;\nende";
    assert_eq!(saved(&mut app, &world), expected);
}

#[gpui_kit::test]
fn escape_gives_up_going_to_a_line(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.press("ctrl-g");
    app.press("escape");

    assert!(!app.has("editor-jump"));
    assert!(app.has("editor-save"));
}

#[gpui_kit::test]
fn another_file_type_is_picked_below_the_text(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);
    assert_eq!(name(&mut app, "editor-type"), "nginx, Dateityp ändern");

    app.click("editor-type");
    assert!(
        app.height("popup-menu") <= px(360.),
        "the long list does not cover the window"
    );
    app.choose("Apache");

    assert_eq!(name(&mut app, "editor-type"), "Apache, Dateityp ändern");
    input(&mut app, "#");
    assert!(app.has("editor-unsaved"), "the text has the keyboard again");

    app.click("editor-type");
    app.press("escape");
    assert!(app.has("editor-save"), "Escape closed only the list");
    app.press("ctrl-home");
    input(&mut app, "#");
    assert!(saved(&mut app, &world).starts_with("##listen"));
}

#[gpui_kit::test]
fn line_breaks_are_switched_above_the_text_and_kept(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    app.click("editor-wrap");
    assert_eq!(App::saved_setting(&world, "/editor_wrap"), true);
    app.click("editor-wrap");
    assert_eq!(App::saved_setting(&world, "/editor_wrap"), false);
}

#[gpui_kit::test]
fn size_and_line_breaks_are_chosen_in_the_settings(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = connected(&world, cx);

    app.press("ctrl-,");
    app.click(("settings-page", 2_usize));
    app.click("editor-wrap-lines");
    app.click("choice-editor-size");
    app.press("down");
    app.press("enter");

    assert_eq!(App::saved_setting(&world, "/editor_wrap"), true);
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Large");
}

#[gpui_kit::test]
fn the_menu_of_a_file_also_leads_to_another_program(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = connected(&world, cx);

    app.right_click(("remote-files", CONF));
    app.choose_advanced(OUTSIDE);

    assert_eq!(launches(&world), 1);
    assert!(!app.has("editor-save"));
}

#[gpui_kit::test]
fn the_menu_does_not_offer_another_program_twice(cx: &mut TestAppContext) {
    let world = world(TEXT);
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    let mut app = connected(&world, cx);

    app.right_click(("remote-files", CONF));

    // The other entry is there, so the menu and "Erweitert" are open.
    let offered = app.menu_offers([OUTSIDE, "Zugriffsrechte …"]);
    assert_eq!(offered, [false, true]);
}

#[gpui_kit::test]
fn a_file_still_being_sent_can_move_to_another_program(cx: &mut TestAppContext) {
    let world = world(b"old");
    let mut app = opened(&world, cx);
    world.server().held.store(true, Ordering::Relaxed);
    retype_all(&mut app, "new");
    app.press("ctrl-s");
    app.press("ctrl-w");
    assert!(!app.has("editor-save"));

    app.right_click(("remote-files", CONF));
    app.choose_advanced(OUTSIDE);
    world.server().release();
    app.wait();

    assert_eq!(launches(&world), 1);
    assert!(!app.has("editor-save"));
    assert_eq!(world.server().content(REMOTE), b"new");
}

/// Turns the wheel with Ctrl over the text, `notches` up.
fn zoom(app: &mut App, notches: f32) {
    // The text lies below the tabs, which are all of the editor a test knows by name.
    let tab = app
        .cx
        .update(|window, _| window.find(("editor-tab", 0_usize)).bounds().center());
    let position = tab + point(px(100.), px(200.));
    app.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., notches)),
        modifiers: Modifiers::control(),
        ..ScrollEvent::default()
    });
    app.settle();
}

#[gpui_kit::test]
fn ctrl_and_the_wheel_change_the_letters_up_to_the_ends(cx: &mut TestAppContext) {
    let world = world(TEXT);
    let mut app = opened(&world, cx);

    zoom(&mut app, 1.);
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Large");
    for _ in 0..3 {
        zoom(&mut app, 1.);
    }
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Larger");
    for _ in 0..5 {
        zoom(&mut app, -1.);
    }
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Small");

    // A touchpad turns in small parts, which count once they make a notch.
    zoom(&mut app, 0.5);
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Small");
    zoom(&mut app, 0.5);
    assert_eq!(App::saved_setting(&world, "/editor_font_size"), "Normal");
}

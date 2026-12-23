//! Keys of one's own and color schemes from the data folder.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use std::fs;

use common::{App, World};
use gpui_kit::{Rgba, TestAppContext};

/// Position of "Hochladen" on the page of the shortcuts.
const UPLOAD: usize = 1;

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("note.txt", "note");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn key_page(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click(("settings-page", 3_usize));
}

fn background(app: &mut App<'_>) -> Rgba {
    app.cx
        .update(|_, cx| sluice_app::theme::current(cx).colors.bg)
}

#[gpui_kit::test]
fn new_keys_take_the_place_of_the_old_ones(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    key_page(&mut app);
    app.click(("key", UPLOAD));
    app.press("ctrl-j");
    app.click("settings-close");
    app.click(("local-files", 0_usize));
    app.press("ctrl-u");
    app.wait();
    assert_eq!(world.server().size("/srv/note.txt"), None);
    app.press("ctrl-j");
    app.wait();

    assert_eq!(world.server().size("/srv/note.txt"), Some(4));
    assert_eq!(App::saved_setting(&world, "/shortcuts/upload"), "ctrl+j");
}

#[gpui_kit::test]
fn keys_that_are_in_use_move_and_unusable_ones_are_refused(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    key_page(&mut app);
    app.click(("key", UPLOAD));
    app.press("j");
    app.press("ctrl-c");
    assert_eq!(
        App::saved_setting(&world, "/shortcuts/upload"),
        serde_json::Value::Null
    );
    // Still waiting, so these are taken and no new tab opens.
    app.press("ctrl-t");

    assert!(!app.has(("tab", 1_usize)));
    assert_eq!(App::saved_setting(&world, "/shortcuts/upload"), "ctrl+t");
    assert_eq!(App::saved_setting(&world, "/shortcuts/new-tab"), "");

    app.click("keys-reset");
    assert_eq!(
        App::saved_setting(&world, "/shortcuts"),
        serde_json::json!({})
    );
}

#[gpui_kit::test]
fn escape_gives_up_choosing_and_backspace_removes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    key_page(&mut app);
    app.click(("key", UPLOAD));
    app.press("escape");
    assert!(app.has("settings-close"), "only the waiting ends");
    app.press("ctrl-j");
    assert_eq!(world.saved("settings.json"), "", "nothing waits any more");
    app.click(("key", UPLOAD));
    app.press("backspace");

    assert_eq!(App::saved_setting(&world, "/shortcuts/upload"), "");
}

#[gpui_kit::test]
fn an_own_scheme_is_in_force_from_the_start(cx: &mut TestAppContext) {
    let world = World::new();
    fs::create_dir_all(world.folder.0.join("themes")).unwrap();
    world.seed("themes/wald.json", r##"{"bg":"#102030"}"##);
    world.seed(
        "settings.json",
        r#"{"appearance":{"scheme":{"Own":"wald"}}}"#,
    );

    let mut app = world.start(cx);

    assert_eq!(background(&mut app), gpui_kit::rgb(0x10_2030));
}

#[gpui_kit::test]
fn a_new_scheme_is_written_chosen_opened_and_read_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    let graphit = background(&mut app);

    app.press("ctrl-,");
    app.click("scheme-new");

    let file = world.folder.0.join("themes").join("eigenes.json");
    assert_eq!(world.editor.0.lock().unwrap()[0].0, file);
    let chosen = App::saved_setting(&world, "/appearance/scheme/Own");
    assert_eq!(chosen, "eigenes");
    assert_eq!(background(&mut app), graphit, "a copy looks the same");

    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("\"#0C0D0F\"", "\"#102030\"")).unwrap();
    app.click("scheme-reload");

    assert_eq!(background(&mut app), gpui_kit::rgb(0x10_2030));
}

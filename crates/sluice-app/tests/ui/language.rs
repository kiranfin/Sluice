//! The language the app speaks: that of Windows, unless the settings say otherwise.

use crate::common::{self, App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use sluice_core::UiLanguage;

/// What the button for another tab is called, which names its keys.
fn new_tab(app: &mut App<'_>) -> String {
    app.cx.update(|window, _| {
        let button = window.find("new-tab");
        button.label().unwrap_or_default().to_owned()
    })
}

#[gpui_kit::test]
fn an_english_windows_gets_english_key_names(cx: &mut TestAppContext) {
    let mut world = World::new();
    world.windows_speaks = UiLanguage::English;

    let mut app = world.start(cx);

    assert!(new_tab(&mut app).ends_with("(Ctrl+T)"));
}

#[gpui_kit::test]
fn the_setting_wins_over_windows(cx: &mut TestAppContext) {
    let mut world = World::new();
    world.windows_speaks = UiLanguage::English;
    world.seed("settings.json", r#"{"language":"German"}"#);

    let mut app = world.start(cx);

    assert!(new_tab(&mut app).ends_with("(Strg+T)"));
}

#[gpui_kit::test]
fn what_goes_wrong_while_loading_is_said_in_the_chosen_language(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed(
        "settings.json",
        r#"{"language":"English","appearance":{"scheme":{"Own":"gone"}}}"#,
    );

    let mut app = world.start(cx);

    app.listen();
    let heard = app.heard();
    assert!(heard.says_part("is missing"), "{:?}", heard.texts());
}

#[gpui_kit::test]
fn a_changed_language_is_spoken_at_once(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    assert!(new_tab(&mut app).ends_with("(Strg+T)"));

    // As a second Sluice would save it; the first reads it when it comes to the front.
    world.seed("settings.json", r#"{"language":"English"}"#);
    app.cx.deactivate_window();
    app.cx.update(|window, _| window.activate_window());
    app.settle();

    assert!(new_tab(&mut app).ends_with("(Ctrl+T)"));
}

#[gpui_kit::test]
fn the_setting_changes_the_language_and_is_kept(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    let mut app = world.start(cx);
    // Connected, so that the window has the keyboard for Ctrl+,.
    app.click(("server", 0_usize));
    app.press("ctrl-,");

    // From "Wie Windows" over "Deutsch" to "English".
    app.click("choice-language");
    app.press("down");
    app.press("down");
    app.press("enter");

    assert!(new_tab(&mut app).ends_with("(Ctrl+T)"));
    assert!(world.saved("settings.json").contains("English"));
    // The lists of the page are made anew, and the dialog still hears the keyboard.
    assert!(app.has("choice-language"));
    app.press("escape");
    assert!(!app.has("choice-language"));
}

//! The language the app speaks: that of Windows, unless the settings say otherwise.

use crate::common::{App, World};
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

//! Who made Sluice and what changed in it.

use crate::common::{self, App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

fn world() -> World {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world
}

fn open_from_help(app: &mut App, entry: &str) {
    app.click("menu-help");
    app.choose(entry);
}

fn says(app: &mut App, part: &str) -> bool {
    app.listen();
    app.heard().says_part(part)
}

#[gpui_kit::test]
fn the_about_box_names_who_made_it_and_leads_to_the_project(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    open_from_help(&mut app, "Über Sluice");

    assert!(says(&mut app, "Entwickelt von kiranfin"));
    app.click("about-github");
    let opened = app.cx.cx.opened_url();
    assert_eq!(
        opened.as_deref(),
        Some("https://github.com/kiranfin/Sluice")
    );
}

#[gpui_kit::test]
fn the_about_box_leads_to_the_changelog_with_the_installed_version(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    open_from_help(&mut app, "Über Sluice");

    app.click("about-changelog");

    assert!(app.has("changelog-list"));
    assert!(!app.has("about-ok"));
    assert!(says(&mut app, env!("CARGO_PKG_VERSION")));
    assert!(says(&mut app, "Installiert"));
}

#[gpui_kit::test]
fn the_changelog_is_read_and_closed_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    open_from_help(&mut app, "Changelog");
    assert!(app.has_keyboard("changelog-close"));
    let start = app.top("changelog-text");

    app.press("pagedown");
    assert!(app.top("changelog-text") < start);
    app.press("end");
    let end = app.top("changelog-text");
    app.press("up");
    assert!(app.top("changelog-text") > end);
    app.press("home");
    assert_eq!(app.top("changelog-text"), start);

    app.press("escape");
    assert!(!app.has("changelog-list"));
}

#[gpui_kit::test]
fn the_search_finds_the_changelog_in_english_too(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"language":"English"}"#);
    let mut app = world.start(cx);
    app.click(("server", 0_usize));

    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input("Changelog", cx));
    app.settle();
    app.press("enter");

    assert!(app.has("changelog-list"));
    assert!(says(&mut app, "Installed"));
}

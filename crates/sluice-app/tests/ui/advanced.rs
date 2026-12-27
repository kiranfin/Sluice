//! "Erweitert" in the server form, the right click menu and the settings: folded until it is
//! needed, and never hiding what is wrong.

use crate::common::{App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use serde_json::{Value, json};

fn saved(world: &World) -> Value {
    serde_json::from_str(&world.saved("servers.json")).unwrap()
}

/// Two servers, the first of which has `extra` set.
fn seeded(extra: &Value) -> World {
    let world = World::new();
    world.seed_two_servers();
    let mut servers = saved(&world);
    for (field, value) in extra.as_object().unwrap() {
        servers[0][field] = value.clone();
    }
    world.seed("servers.json", &servers.to_string());
    world
}

fn managing<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click("nav-servers");
    app
}

fn heading(app: &mut App<'_>) -> (String, Option<bool>) {
    app.cx.update(|window, _| {
        let heading = window.find("advanced");
        let label = heading.label().unwrap_or_default().to_owned();
        (label, heading.expanded())
    })
}

fn open(app: &mut App<'_>) -> bool {
    heading(app).1 == Some(true)
}

/// Folds the part again, wherever the form is scrolled to.
fn fold(app: &mut App<'_>) {
    app.scroll_form(2000.);
    app.scroll_form(-250.);
    app.click("advanced");
    assert!(!open(app));
}

#[gpui_kit::test]
fn it_is_folded_on_opening_and_stays_as_left_until_the_dialog_closes(cx: &mut TestAppContext) {
    let world = seeded(&json!({}));
    let mut app = managing(&world, cx);
    assert_eq!(heading(&mut app), ("Erweitert".to_owned(), Some(false)));
    assert!(!app.has("web-address"));

    app.unfold_advanced();
    app.scroll_form(2000.);
    app.scroll_form(-250.);
    app.fill("web-address", "https://example.net");
    app.click("save");
    assert!(open(&mut app), "saving leaves it open");

    app.click(("manage-server", 1_usize));
    assert!(open(&mut app), "so does another server");

    app.click("close-manager");
    app.click("nav-servers");
    assert!(!open(&mut app));
}

#[gpui_kit::test]
fn the_heading_says_how_much_is_in_use(cx: &mut TestAppContext) {
    let world = seeded(&json!({
        "web_address": "https://example.net",
        "no_versions": true,
        "ignore": ["dist"],
        "bookmarks": [{ "remote": "/var" }],
    }));
    let mut app = managing(&world, cx);

    assert_eq!(heading(&mut app).0, "Erweitert (3 aktiv)");

    app.unfold_advanced();
    app.click("keep-versions");
    assert_eq!(heading(&mut app).0, "Erweitert (2 aktiv)");
}

#[gpui_kit::test]
fn folding_loses_nothing(cx: &mut TestAppContext) {
    let extra = json!({
        "web_address": "https://example.net",
        "no_versions": true,
        "ignore": ["dist"],
        "commands": [{ "id": "build", "name": "Bauen", "line": "make", "folder": null }],
        "after_upload": "build",
    });
    let world = seeded(&extra);
    let mut app = managing(&world, cx);

    app.retype("name", "web-2");
    app.click("save");

    let server = &saved(&world)[0];
    assert_eq!(server["name"], "web-2");
    for (field, value) in extra.as_object().unwrap() {
        assert_eq!(&server[field], value, "{field}");
    }
}

#[gpui_kit::test]
fn a_wrong_web_address_opens_it_at_the_field(cx: &mut TestAppContext) {
    let world = seeded(&json!({}));
    let mut app = managing(&world, cx);
    app.unfold_advanced();
    app.scroll_form(2000.);
    app.scroll_form(-250.);
    app.fill("web-address", "example.net");
    fold(&mut app);

    app.click("save");

    assert!(open(&mut app));
    assert!(app.field_in_form_view("web-address"));
}

#[gpui_kit::test]
fn an_unfinished_command_opens_it_at_the_command(cx: &mut TestAppContext) {
    let world = seeded(&json!({}));
    let mut app = managing(&world, cx);
    app.unfold_advanced();
    app.click("command-add");
    app.scroll_form_down();
    app.fill("command-name", "Bauen");
    fold(&mut app);
    app.scroll_form(2000.);

    app.click("save");

    assert!(open(&mut app));
    assert!(app.field_in_form_view("command-name"));
}

#[gpui_kit::test]
fn verwalten_in_the_star_menu_opens_it(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(crate::common::FINGERPRINT);
    let mut app = world.start(cx);
    app.click(("server", 0_usize));

    app.click("remote-star");
    app.choose("Verwalten …");

    assert!(open(&mut app));
    assert!(app.in_form_view("no-pairs"));
}

/// Connected to a linked server, with a file on each side.
fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(crate::common::FINGERPRINT);
    world.write_local("index.html", "here");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn the_submenu_works_with_the_keys_and_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click(("remote-files", 1_usize));
    app.right_click(("remote-files", 1_usize));

    // Up from nothing is the end of the menu, and "Erweitert" the seventh entry from there.
    for _ in 0..7 {
        app.press("up");
    }
    // There is no room on the right here, so it opens to the left, and that arrow leads in.
    app.press("left");
    assert!(app.has("submenu"));
    // Down from the first entry to the scp command.
    for _ in 0..4 {
        app.press("down");
    }
    app.press("enter");

    let copied = app.cx.read_from_clipboard().and_then(|item| item.text());
    assert!(copied.is_some_and(|text| text.starts_with("scp ")));
    assert!(!app.has("popup-menu"));
    app.press("f2");
    assert!(app.has("row-name"), "the list has the keyboard again");
}

#[gpui_kit::test]
fn on_this_pc_the_other_program_is_offered_directly(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click(("local-files", 0_usize));
    app.right_click(("local-files", 0_usize));

    let offered = app.cx.update(|window, _| {
        let menu = window.within("popup-menu");
        let found = |label| menu.try_find_by_label(label).is_some();
        (
            found("Mit externem Programm bearbeiten"),
            found("Erweitert"),
        )
    });
    assert_eq!(offered, (true, false));
}

#[gpui_kit::test]
fn the_limits_of_the_versions_are_folded_until_asked_for(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    let versions_page = |app: &mut App<'_>| {
        app.press("ctrl-,");
        app.click(("settings-page", 3_usize));
    };

    versions_page(&mut app);
    assert!(!app.has("choice-per-file"));
    assert!(app.has("keep-versions") && app.has("versions-delete"));
    app.click("versions-advanced");
    assert!(app.has("choice-per-file") && app.has("choice-largest") && app.has("choice-total"));

    app.click("settings-close");
    versions_page(&mut app);
    assert!(
        !app.has("choice-per-file"),
        "folded again on the next visit"
    );
}

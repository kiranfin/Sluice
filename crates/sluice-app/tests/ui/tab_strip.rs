//! The tab strip: how tabs are opened, switched and closed.

use crate::common::{App, World};
use gpui_kit::{TestAppContext, px, test::TestWindowExt as _};

const WEB: (&str, usize) = ("nav-server", 0);
const DB: (&str, usize) = ("nav-server", 1);
const FIRST: (&str, usize) = ("tab", 0);
/// The rows of the server column of `web`: the folder `assets`, then `index.html`.
const WEB_ENTRIES: usize = 2;

/// Two servers ready to connect.
fn world() -> World {
    let world = World::new();
    world.seed_two_accounts();
    world
}

#[gpui_kit::test]
fn a_server_takes_a_free_tab_and_is_found_again_where_it_is(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    assert_eq!(app.count("tab"), 1);

    app.click(WEB);
    assert_eq!(app.count("tab"), 1, "the empty tab is used");
    app.click(DB);
    assert_eq!(app.count("tab"), 2, "web stays connected");
    app.click(WEB);

    assert_eq!(app.count("tab"), 2);
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
    assert_eq!(*world.connector.logins.lock().unwrap(), 2);
}

#[gpui_kit::test]
fn keys_open_switch_and_close_tabs(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);

    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2);
    assert!(app.has(("server", 0_usize)), "an empty tab offers servers");
    app.press("ctrl-tab");
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
    app.press("ctrl-shift-tab");
    app.press("ctrl-w");

    assert_eq!(app.count("tab"), 1);
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
}

#[gpui_kit::test]
fn the_last_tab_becomes_an_empty_one(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);

    app.click(("close-tab", 0_usize));

    assert_eq!(app.count("tab"), 1);
    assert!(app.has(("server", 0_usize)));
}

#[gpui_kit::test]
fn a_server_can_be_opened_in_a_tab_of_its_own(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);

    app.right_click(WEB);
    app.choose("In neuem Tab verbinden");

    assert_eq!(app.count("tab"), 2);
    assert_eq!(*world.connector.logins.lock().unwrap(), 2);
}

#[gpui_kit::test]
fn the_menus_of_the_right_button_close_with_escape(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    for target in [WEB, FIRST] {
        app.right_click(target);
        assert!(app.has("popup-menu"));
        app.press("escape");
        assert!(!app.has("popup-menu"));
    }
}

#[gpui_kit::test]
fn many_tabs_leave_room_for_the_window_buttons(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    for _ in 0..30 {
        app.press("ctrl-t");
    }

    // Three buttons of 46 px and 36 px to move the window.
    assert!(app.room_right_of("new-tab") >= px(174.));
}

/// What the tabs are called, from the left, without what they say about their state.
fn servers(app: &mut App<'_>) -> Vec<String> {
    let count = app.count("tab");
    app.cx.update(|window, _| {
        (0..count)
            .filter_map(|index| window.find(("tab", index)).label().map(str::to_owned))
            .map(|label| label.split(',').next().unwrap_or_default().to_owned())
            .collect()
    })
}

#[gpui_kit::test]
fn tabs_keep_their_connection_when_their_order_changes(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);
    app.click(DB);
    assert_eq!(servers(&mut app), ["web", "db"]);
    let db_rows = app.count("remote-files");

    app.drag(("tab", 1_usize), FIRST);

    assert_eq!(servers(&mut app), ["db", "web"]);
    assert_eq!(app.count("remote-files"), db_rows, "db stays in front");
    app.press("ctrl-shift-pagedown");
    assert_eq!(servers(&mut app), ["web", "db"]);
    app.press("ctrl-shift-pageup");
    app.press("ctrl-shift-pageup");
    assert_eq!(servers(&mut app), ["db", "web"], "it stops at the end");
    app.click(("tab", 1_usize));
    assert_eq!(app.count("remote-files"), WEB_ENTRIES);
    assert_eq!(*world.connector.logins.lock().unwrap(), 2);
}

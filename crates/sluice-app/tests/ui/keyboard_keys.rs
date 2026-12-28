//! The keys of lists, menus, areas and dialogs.

use crate::keyboard::{chosen, connected, type_text, world};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

#[gpui_kit::test]
fn a_dialog_keeps_tab_inside_and_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.press("ctrl-2");
    app.press("end");
    let selected = chosen(&mut app);

    app.press("delete");
    assert!(app.has_keyboard("dialog-cancel"));
    for _ in 0..3 {
        app.press("tab");
    }
    assert!(
        app.has_keyboard("dialog-cancel"),
        "three stops, round again"
    );
    app.press("escape");

    assert!(!app.has("dialog-confirm"));
    app.press("delete");
    assert!(app.has("dialog-confirm"), "the list has the keyboard again");
    assert_eq!(chosen(&mut app), selected);
}

#[gpui_kit::test]
fn the_lists_move_by_the_page_and_to_their_ends(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.press("ctrl-1");

    app.press("end");
    let last = chosen(&mut app);
    assert!(last.ends_with("new.txt"), "{last}");
    app.press("home");
    assert!(chosen(&mut app).ends_with("assets"));
    app.press("pagedown");
    assert_eq!(chosen(&mut app), last);
    app.press("pageup");
    assert!(chosen(&mut app).ends_with("assets"));
    app.press("shift-end");
    app.press("delete");
    assert!(app.has("dialog-confirm"), "all three are selected");
}

#[gpui_kit::test]
fn the_menu_key_and_shift_f10_open_the_menu_of_the_row(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.press("ctrl-1");
    app.press("down");
    app.press("down");

    for key in ["menu", "shift-f10"] {
        app.press(key);
        assert!(app.has("popup-menu"), "{key}");
        app.press("escape");
        assert!(!app.has("popup-menu"), "{key}");
    }
    assert_eq!(
        chosen(&mut app),
        world.site().join("index.html").display().to_string(),
        "the row stays selected"
    );
}

#[gpui_kit::test]
fn tab_goes_through_the_four_areas(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.press("ctrl-1");

    app.press("tab");
    app.press("end");
    assert!(chosen(&mut app).starts_with("/srv/"), "the server");
    app.press("shift-tab");
    app.press("end");
    assert!(chosen(&mut app).ends_with("new.txt"), "this PC again");
    // Back to the sidebar, where Enter connects and the files take the keyboard.
    app.press("shift-tab");
    app.press("enter");
    app.press("end");
    assert!(chosen(&mut app).ends_with("new.txt"));
}

#[gpui_kit::test]
fn f1_lists_the_keys_and_a_field_narrows_them(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.press("f1");
    assert!(app.has(("overview-key", 0_usize)));
    let all = app.count("overview-key");
    app.cx
        .update(|window, cx| window.within("overview-filter").click("input-state", cx));
    type_text(&mut app, "hochladen");
    assert!(app.count("overview-key") < all);
    app.press("ctrl-a");
    type_text(&mut app, "nothing like that");
    assert_eq!(app.count("overview-key"), 0);

    app.click("overview-change");
    assert!(!app.has("overview-change"));
    assert!(app.has(("key", 0_usize)), "the page of the keys");
}

#[gpui_kit::test]
fn a_new_server_starts_in_its_first_field(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.press("ctrl-n");
    type_text(&mut app, "staging");

    app.press("tab");
    app.press("escape");
    assert!(app.has("dialog-confirm"), "there is something to lose");
}

#[gpui_kit::test]
fn the_server_list_has_its_menu_on_the_keyboard(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    app.press("menu");
    assert!(app.has("popup-menu"));
    app.press("escape");
    assert!(!app.has("popup-menu"));
    app.press("enter");
    app.wait();
    assert!(app.has(("remote-files", 0_usize)), "still on the list");
}

#[gpui_kit::test]
fn ctrl_3_leads_below_the_files_and_shift_tab_back(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.press("ctrl-3");
    app.press("shift-tab");
    app.press("end");

    assert!(chosen(&mut app).starts_with("/srv/"), "the server");
}

#[gpui_kit::test]
fn the_second_key_of_the_terminal_leads_in_and_out(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.press("ctrl-2");
    app.press("end");
    let selected = chosen(&mut app);

    app.press("ctrl-shift-t");
    assert!(app.has("terminal-grid"));
    app.press("ctrl-shift-t");

    assert_eq!(chosen(&mut app), selected, "back on the files");
}

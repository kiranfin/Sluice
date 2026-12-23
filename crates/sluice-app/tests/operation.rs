//! Settings, sizes that can be dragged, menus and keys.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

use common::{App, World};
use gpui_kit::{TestAppContext, px};

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("note.txt", "note");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

#[gpui_kit::test]
fn settings_survive_a_restart(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.click("close-manager");

    app.press("ctrl-,");
    app.click(("settings-page", 1_usize));
    app.click("show-sidebar");
    app.click("show-bottom");
    app.click("settings-close");
    assert!(!app.has("settings-close"));

    let mut again = world.start(cx);
    again.click("close-manager");
    assert!(!again.has("nav-add"), "the list of servers stays hidden");
    assert!(again.has("close-queue"), "the transfers stay open");
}

#[gpui_kit::test]
fn a_color_scheme_is_chosen_from_its_field(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.press("ctrl-,");

    app.click("choice-scheme");
    app.press("escape");
    assert!(app.has("settings-close"), "Escape only closes the list");

    app.click("choice-scheme");
    app.press("down");
    app.press("down");
    app.press("enter");

    let scheme = App::saved_setting(&world, "/appearance/scheme");
    assert_eq!(scheme, "Hell");
    app.press("escape");
    assert!(!app.has("settings-close"));
}

#[gpui_kit::test]
fn the_view_menu_changes_the_row_height(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("menu-view");
    app.choose("Luftig");

    let density = App::saved_setting(&world, "/appearance/density");
    assert_eq!(density, "Airy");
}

#[gpui_kit::test]
fn dragged_sizes_are_saved(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    let before = app.width(("local-sort", 1_usize));

    app.drag_by(("local-grip", 1_usize), -40., 0.);
    app.drag_by(("split-columns", 1_usize), -100., 0.);
    app.click("queue");
    app.drag_by(("split-bottom", 1_usize), 0., -60.);
    app.wait();

    assert!(app.width(("local-sort", 1_usize)) > before);
    let size = App::saved_setting(&world, "/layout/local_columns/size");
    assert_eq!(size, 118);
    let split = App::saved_setting(&world, "/layout/split");
    assert!(split.as_u64().is_some(), "{split}");
    let height = App::saved_setting(&world, "/layout/bottom_height");
    assert_eq!(height, 250);
}

#[gpui_kit::test]
fn keys_upload_the_selection_and_show_hidden_files(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("note.txt", "note");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));

    app.click(("local-files", 0_usize));
    app.press("ctrl-u");
    app.wait();
    app.press("ctrl-h");

    assert_eq!(world.server().size("/srv/note.txt"), Some(4));
    assert_eq!(App::saved_setting(&world, "/show_hidden"), true);
}

#[gpui_kit::test]
fn a_hidden_column_keeps_nothing_selected(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click(("local-files", 0_usize));

    app.press("ctrl-,");
    app.click(("settings-page", 1_usize));
    app.click("choice-panes");
    app.press("down");
    app.press("enter");
    app.click("settings-close");
    app.press("delete");

    assert!(
        !app.has(("local-files", 0_usize)),
        "only the server is left"
    );
    assert!(
        !app.has("dialog-confirm"),
        "nothing out of sight is deleted"
    );
}

#[gpui_kit::test]
fn the_help_menu_tells_what_sluice_is(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("menu-help");
    app.choose("Über Sluice");
    assert!(app.has("about-ok"));
    app.press("escape");

    assert!(!app.has("about-ok"));
}

#[gpui_kit::test]
fn the_file_menu_leads_to_the_filezilla_import(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.click("menu-file");
    app.choose("Aus FileZilla übernehmen …");
    app.wait();

    assert!(app.has("close-manager"));
    assert!(app.has("dialog-confirm"), "there is nothing to take over");
}

#[gpui_kit::test]
fn a_narrow_list_keeps_room_for_the_names(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    app.drag_by(("split-columns", 1_usize), -600., 0.);

    assert!(app.width(("local-sort", 0_usize)) >= px(130.));
}

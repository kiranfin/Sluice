//! How the window is arranged: the proportion of the file lists, the narrow server list and
//! the accent from the color wheel.

use crate::common::{self, App, World};
use gpui_kit::{TestAppContext, px};

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("note.txt", "note");
    world.server().add_file("/srv/index.html");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// How much of the room of both lists the left one has.
fn left_share(app: &mut App) -> f32 {
    let left = f32::from(app.width(("local-files", 0_usize)));
    let right = f32::from(app.width(("remote-files", 0_usize)));
    left / (left + right)
}

#[gpui_kit::test]
fn equal_lists_stay_equal_when_the_window_changes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);

    for (width, height) in [(1100., 760.), (1900., 1000.), (1300., 800.)] {
        app.resize(width, height);
        let share = left_share(&mut app);
        assert!((share - 0.5).abs() < 0.005, "{share} at {width}");
    }
}

#[gpui_kit::test]
fn unequal_lists_keep_their_proportion_when_the_window_changes(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("settings.json", r#"{"layout":{"split_share":300}}"#);
    let mut app = connected(&world, cx);

    for (width, height) in [(1900., 1000.), (1300., 800.), (1700., 900.)] {
        app.resize(width, height);
        let share = left_share(&mut app);
        assert!((share - 0.3).abs() < 0.01, "{share} at {width}");
    }
}

#[gpui_kit::test]
fn the_server_list_collapses_still_connects_and_stays_so(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().add_file("/srv/index.html");
    let mut app = world.start(cx);

    app.click("fold-sidebar");
    assert_eq!(app.width("sidebar"), px(48.));
    app.click(("nav-server", 0_usize));
    app.wait();

    assert!(
        app.has(("remote-files", 0_usize)),
        "connected from the rail"
    );
    assert_eq!(App::saved_setting(&world, "/layout/sidebar_narrow"), true);
    let mut again = world.start(cx);
    assert_eq!(again.width("sidebar"), px(48.));
    again.click("fold-sidebar");
    assert_eq!(again.width("sidebar"), px(184.));
}

#[gpui_kit::test]
fn the_size_of_the_window_is_saved_when_it_closes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.resize(1300., 800.);

    assert!(app.cx.simulate_close());
    app.settle();

    assert_eq!(App::saved_setting(&world, "/window/width"), 1300);
    assert_eq!(App::saved_setting(&world, "/window/height"), 800);
    assert_eq!(App::saved_setting(&world, "/window/maximized"), false);
}

#[gpui_kit::test]
fn the_color_wheel_changes_the_accent_and_saves_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.press("ctrl-,");
    assert!(!app.has("accent-wheel"));

    app.click("choice-accent");
    for key in ["down", "down", "down", "enter"] {
        app.press(key);
    }
    // To the right of the middle is red.
    app.drag_by("accent-wheel", 60., 0.);
    app.wait();
    let dragged = App::saved_setting(&world, "/appearance/accent");
    assert!(
        dragged
            .as_str()
            .is_some_and(|c| c.starts_with("#D4") || c.starts_with("#FF")),
        "{dragged}"
    );

    app.retype("accent-code", "#3366CC");
    app.wait();

    assert_eq!(App::saved_setting(&world, "/appearance/accent"), "#3366CC");
    let primary = app
        .cx
        .update(|_, cx| sluice_app::theme::current(cx).colors.primary);
    assert_eq!(primary, gpui_kit::rgb(0x33_66CC));
}

#[gpui_kit::test]
fn a_double_click_on_the_divider_makes_both_lists_equal_again(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("settings.json", r#"{"layout":{"split_share":300}}"#);
    let mut app = connected(&world, cx);

    app.double_click(("split-columns", 1_usize));

    let share = left_share(&mut app);
    assert!((share - 0.5).abs() < 0.005, "{share}");
    assert!(App::saved_setting(&world, "/layout/split_share").is_null());
}

#[gpui_kit::test]
fn a_double_click_gives_the_lower_area_its_height_back(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed(
        "settings.json",
        r#"{"layout":{"bottom_open":true,"bottom_height":320}}"#,
    );
    let mut app = connected(&world, cx);

    app.double_click(("split-bottom", 1_usize));

    assert_eq!(App::saved_setting(&world, "/layout/bottom_height"), 190);
}

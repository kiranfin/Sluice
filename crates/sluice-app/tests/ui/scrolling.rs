//! A notch of the wheel moves a list over several frames, and ends where it would at once.

use std::{fs, time::Duration};

use crate::common::{self, App, World};
use gpui_kit::{
    Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, point, test::TestWindowExt as _,
};

const CALM: &str = r#"{"motion":"Reduced"}"#;

/// A linked pair with more files on this PC than a list shows.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site()).unwrap();
    for number in 0..120 {
        world.write_local(&format!("e{number:03}.txt"), "e");
    }
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// How high up in the window row `row` of this PC is.
fn top(app: &mut App<'_>, row: usize) -> Pixels {
    app.cx
        .update(|window, _| window.find(("local-files", row)).bounds().top())
}

/// A point over the list of this PC, taken while its first rows are still in sight.
fn over_the_list(app: &mut App<'_>) -> Point<Pixels> {
    app.cx
        .update(|window, _| window.find(("local-files", 5_usize)).bounds().center())
}

/// Turns the wheel by `lines` there.
fn turn(app: &mut App<'_>, position: Point<Pixels>, lines: f32) {
    app.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., lines)),
        ..ScrollEvent::default()
    });
    app.settle();
}

/// Draws one frame this much later. Returns whether another one was asked for.
fn frame(app: &mut App<'_>, millis: u64) -> bool {
    app.cx
        .executor()
        .advance_clock(Duration::from_millis(millis));
    let ran = app.cx.update(gpui_kit::Window::simulate_next_frame);
    app.settle();
    ran > 0
}

/// Draws frames until none is asked for any more, the fading of the bar included.
fn frames(app: &mut App<'_>) {
    let mut count = 0;
    while frame(app, 16) {
        count += 1;
        assert!(count < 500, "it never stands still");
    }
}

#[gpui_kit::test]
fn one_notch_ends_where_it_does_at_once_only_over_several_frames(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let list = over_the_list(&mut app);
    let before = top(&mut app, 8);

    turn(&mut app, list, -3.);
    assert_eq!(top(&mut app, 8), before, "nothing jumps");
    frame(&mut app, 16);
    let on_the_way = top(&mut app, 8);
    assert!(on_the_way < before);
    frames(&mut app);
    let after = top(&mut app, 8);
    assert!(after < on_the_way);

    // Turned back, it is exactly where it was.
    turn(&mut app, list, 3.);
    frames(&mut app);
    assert_eq!(top(&mut app, 8), before);
}

#[gpui_kit::test]
fn with_reduced_motion_it_is_there_at_once(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", CALM);
    let mut app = connected(&world, cx);
    let list = over_the_list(&mut app);
    let before = top(&mut app, 8);

    turn(&mut app, list, -3.);

    let after = top(&mut app, 8);
    assert!(after < before);
    frames(&mut app);
    assert_eq!(top(&mut app, 8), after, "nothing follows");
}

#[gpui_kit::test]
fn both_ways_of_scrolling_end_at_the_same_place(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let list = over_the_list(&mut app);
    for lines in [-3., -6., -3.] {
        turn(&mut app, list, lines);
        frame(&mut app, 16);
    }
    frames(&mut app);
    let smooth = top(&mut app, 20);

    app.press("ctrl-,");
    app.click(("settings-page", 0_usize));
    app.click("reduce-motion");
    app.click("settings-close");
    turn(&mut app, list, 12.);
    turn(&mut app, list, -12.);
    assert_eq!(top(&mut app, 20), smooth);
}

#[gpui_kit::test]
fn a_touchpad_is_left_as_it_is(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let list = over_the_list(&mut app);
    let before = top(&mut app, 8);

    turn(&mut app, list, -0.75);

    let after = top(&mut app, 8);
    assert!(after < before);
    frames(&mut app);
    assert_eq!(top(&mut app, 8), after, "nothing follows");
}

#[gpui_kit::test]
fn a_key_stops_what_is_left_of_a_turn(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let list = over_the_list(&mut app);
    app.click(("local-files", 2_usize));
    let at_the_top = top(&mut app, 0);
    turn(&mut app, list, -30.);
    frame(&mut app, 16);

    app.press("home");
    frames(&mut app);

    assert_eq!(top(&mut app, 0), at_the_top);
}

//! Pulling the pointer over a list: a frame marks rows, the name carries them.

use std::fs;

use crate::{
    common::{self, App, World, name_of},
    helpers::chosen,
};
use gpui_kit::{
    ElementId, Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px,
    test::TestWindowExt as _,
};

/// Rows of this PC in [`world`]: the folder first, then by name.
const ASSETS: usize = 0;
const A: usize = 1;
const B: usize = 2;
const C: usize = 3;
const D: usize = 4;
/// Below the five rows there are.
const BELOW: usize = 8;

/// A linked pair with the folder `assets` and the files `a.txt` to `d.txt` on this PC.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
        world.write_local(name, name);
    }
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// A point of the free space beside the name in row `row` of this PC, also below the rows.
fn beside(app: &mut App<'_>, row: usize) -> Point<Pixels> {
    let first = app
        .cx
        .update(|window, _| window.find(("local-files", ASSETS)).bounds());
    let down = first.size.height * f32::from(u16::try_from(row).unwrap());
    point(
        first.left() + first.size.width * 0.45,
        first.center().y + down,
    )
}

fn center(app: &mut App<'_>, id: impl Into<ElementId>) -> Point<Pixels> {
    let id = id.into();
    app.cx.update(|window, _| window.find(id).bounds().center())
}

/// Presses at `from` and moves to `to` without letting go.
fn hold(app: &mut App<'_>, from: Point<Pixels>, to: Point<Pixels>, keys: Modifiers) {
    app.cx.simulate_mouse_down(from, MouseButton::Left, keys);
    app.settle();
    for part in [0.5, 1.] {
        let at = from + point((to.x - from.x) * part, (to.y - from.y) * part);
        app.cx.simulate_mouse_move(at, MouseButton::Left, keys);
        app.settle();
    }
}

fn let_go(app: &mut App<'_>, at: Point<Pixels>) {
    app.cx
        .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    app.settle();
}

fn pull(app: &mut App<'_>, from: usize, to: usize, keys: Modifiers) {
    let (from, to) = (beside(app, from), beside(app, to));
    hold(app, from, to, keys);
    let_go(app, to);
}

#[gpui_kit::test]
fn a_frame_marks_the_rows_it_touches_folders_too(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    pull(&mut app, ASSETS, B, Modifiers::none());
    assert_eq!(chosen(&world, &mut app), ["assets", "a.txt", "b.txt"]);

    // Without a key the old selection goes.
    pull(&mut app, D, C, Modifiers::none());
    assert_eq!(chosen(&world, &mut app), ["c.txt", "d.txt"]);
}

#[gpui_kit::test]
fn with_shift_a_frame_adds_and_with_ctrl_it_flips(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("local-files", A));

    pull(&mut app, C, D, Modifiers::shift());
    assert_eq!(chosen(&world, &mut app), ["a.txt", "c.txt", "d.txt"]);

    // A selected row would be carried, so the pull starts on one that is not.
    pull(&mut app, B, C, Modifiers::control());
    assert_eq!(chosen(&world, &mut app), ["a.txt", "b.txt", "d.txt"]);
}

#[gpui_kit::test]
fn escape_ends_the_frame_and_brings_the_selection_back(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("local-files", D));
    let (from, to) = (beside(&mut app, A), beside(&mut app, C));

    hold(&mut app, from, to, Modifiers::none());
    app.press("escape");
    // The pointer is still down and moves on; nothing is marked any more.
    app.cx
        .simulate_mouse_move(from, MouseButton::Left, Modifiers::none());
    let_go(&mut app, from);

    assert_eq!(chosen(&world, &mut app), ["d.txt"]);
}

#[gpui_kit::test]
fn a_click_below_the_last_row_lets_go_of_the_selection(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("local-files", B));
    let below = beside(&mut app, BELOW);

    app.cx.simulate_click(below, Modifiers::control());
    app.settle();
    assert_eq!(chosen(&world, &mut app), ["b.txt"], "Ctrl keeps it");

    app.cx.simulate_click(below, Modifiers::none());
    app.settle();
    assert_eq!(chosen(&world, &mut app), Vec::<String>::new());
}

#[gpui_kit::test]
fn a_frame_can_start_below_the_last_row(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    pull(&mut app, BELOW, C, Modifiers::none());

    assert_eq!(chosen(&world, &mut app), ["c.txt", "d.txt"]);
}

#[gpui_kit::test]
fn a_frame_marks_only_what_the_filter_shows(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("a.log", "log");
    let mut app = connected(&world, cx);
    app.click(("local-files", ASSETS));
    app.press("escape");
    app.press("ctrl-f");
    app.cx.update(|window, cx| window.input(".txt", cx));
    app.settle();

    pull(&mut app, 0, BELOW, Modifiers::none());
    app.press("escape");

    let all_txt = ["a.txt", "b.txt", "c.txt", "d.txt"];
    assert_eq!(chosen(&world, &mut app), all_txt);
}

#[gpui_kit::test]
fn at_the_edge_the_list_scrolls_on_and_marks_what_comes(cx: &mut TestAppContext) {
    let world = world();
    for number in 0..80 {
        world.write_local(&format!("e{number:02}.txt"), "e");
    }
    let mut app = connected(&world, cx);
    let from = beside(&mut app, A);
    let outside = point(from.x, px(5000.));

    hold(&mut app, from, outside, Modifiers::none());
    for _ in 0..5 {
        app.wait();
    }
    let_go(&mut app, outside);

    let marked = chosen(&world, &mut app);
    assert_eq!(marked.len(), 84, "everything below the folder");
    assert_eq!(marked.last().map(String::as_str), Some("e79.txt"));
}

#[gpui_kit::test]
fn a_name_is_still_dragged_to_the_server(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let target = ("remote-files", 1_usize);

    // Pulled from the free space over to the server, nothing travels.
    let (from, to) = (beside(&mut app, B), center(&mut app, target));
    hold(&mut app, from, to, Modifiers::none());
    let_go(&mut app, to);
    assert_eq!(world.server().size("/srv/b.txt"), None);

    app.drag(name_of("local-files", B), target);
    assert_eq!(world.server().size("/srv/b.txt"), Some(5));
}

#[gpui_kit::test]
fn a_selected_row_is_carried_from_anywhere(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    pull(&mut app, A, B, Modifiers::none());

    let (from, to) = (
        beside(&mut app, B),
        center(&mut app, ("remote-files", 1_usize)),
    );
    hold(&mut app, from, to, Modifiers::none());
    let_go(&mut app, to);
    app.wait();

    assert_eq!(world.server().size("/srv/a.txt"), Some(5));
    assert_eq!(world.server().size("/srv/b.txt"), Some(5));
}

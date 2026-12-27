//! Comparing the whole folders, uploading what was ticked and deleting after a question.

use std::{fs, sync::atomic::Ordering};

use crate::common::{self, App, World};
use gpui_kit::{Modifiers, MouseButton, TestAppContext, point, px, test::TestWindowExt as _};

/// The lines of the comparison of [`world`], by path.
const LOGO: usize = 0;
const STYLE: usize = 1;
const INDEX: usize = 2;
const NEW: usize = 3;
const OLD: usize = 4;

/// A linked pair: `index.html` differs, `new.txt` and `css/deep/style.css` only exist here,
/// `assets/logo.svg` and `old.txt` only on the server.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    fs::create_dir_all(world.site().join("css/deep")).unwrap();
    world.write_local("css/deep/style.css", "body {}");
    world.write_local("index.html", "<h1>changed</h1>");
    world.write_local("new.txt", "new");
    world.write_local(".env", "SECRET=1");
    world.server().add_file("/srv/old.txt");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn compared<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = connected(world, cx);
    app.click("compare");
    app.wait();
    app
}

fn ticked(app: &mut App<'_>, line: usize) -> bool {
    app.cx.update(|window, _| {
        let row = window.find(("compare-row", line));
        row.checked() == Some(true)
    })
}

fn label(app: &mut App<'_>, id: &'static str) -> String {
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn only_new_and_changed_files_are_ticked_at_first(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);

    assert_eq!(app.count("compare-row"), 5);
    let ticks = [LOGO, STYLE, INDEX, NEW, OLD].map(|line| ticked(&mut app, line));
    assert_eq!(ticks, [false, true, true, true, false]);
    assert_eq!(label(&mut app, "compare-upload"), "3 hochladen");
    assert!(!app.has("compare-delete"), "nothing is marked for deleting");
}

#[gpui_kit::test]
fn upload_sends_what_is_ticked_and_shows_the_files_again(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);

    app.click("compare-upload");
    app.wait();

    assert!(!app.has("compare-upload"), "the view is closed");
    assert_eq!(world.server().size("/srv/css/deep/style.css"), Some(7));
    assert_eq!(world.server().size("/srv/index.html"), Some(16));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
    assert_eq!(world.server().size("/srv/old.txt"), Some(100));
    assert_eq!(world.server().size("/srv/.env"), Some(100), "ignored");
}

#[gpui_kit::test]
fn a_new_folder_with_nothing_in_it_is_created(cx: &mut TestAppContext) {
    let world = world();
    fs::create_dir_all(world.site().join("cache")).unwrap();
    let mut app = compared(&world, cx);

    app.click("compare-upload");
    app.wait();

    assert!(
        world
            .server()
            .node("/srv/cache")
            .is_some_and(|it| it.folder)
    );
}

#[gpui_kit::test]
fn nothing_is_deleted_without_the_question(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);
    app.click(("compare-row", OLD));

    app.click("compare-delete");
    app.click("dialog-cancel");
    assert_eq!(world.server().size("/srv/old.txt"), Some(100));

    app.click("compare-delete");
    app.click("dialog-confirm");
    app.wait();

    assert_eq!(world.server().size("/srv/old.txt"), None);
    assert_eq!(world.server().size("/srv/assets/logo.svg"), Some(100));
    assert_eq!(app.count("compare-row"), 4, "the line is gone");
}

#[gpui_kit::test]
fn a_file_changed_since_the_comparison_is_not_overwritten(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);
    world.server().write("/srv/index.html", b"someone else");

    app.click("compare-upload");
    app.wait();

    assert_eq!(world.server().content("/srv/index.html"), b"someone else");
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

#[gpui_kit::test]
fn a_newer_server_file_is_ticked_by_hand_and_asked_about(cx: &mut TestAppContext) {
    let world = world();
    world.server().touch_later("/srv/index.html");
    let mut app = compared(&world, cx);
    assert!(!ticked(&mut app, INDEX));
    app.click(("compare-row", INDEX));

    app.click("compare-upload");
    app.click("dialog-cancel");
    assert_eq!(world.server().size("/srv/new.txt"), None, "nothing went");
    assert!(app.has("compare-upload"), "the view stays");

    app.click("compare-upload");
    app.click("dialog-confirm");
    app.wait();

    assert_eq!(world.server().size("/srv/index.html"), Some(16));
}

#[gpui_kit::test]
fn a_filter_hides_lines_but_keeps_their_ticks(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);

    // The chip of what only the server has.
    app.click(("compare-filter", 4_usize));

    assert_eq!(app.count("compare-row"), 2);
    assert_eq!(label(&mut app, "compare-upload"), "3 hochladen");
}

#[gpui_kit::test]
fn the_box_above_the_list_leaves_server_files_alone(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);

    app.click("compare-all");
    assert_eq!(label(&mut app, "compare-upload"), "Hochladen");
    app.click("compare-all");

    assert_eq!(label(&mut app, "compare-upload"), "3 hochladen");
    assert!(!ticked(&mut app, OLD));
}

#[gpui_kit::test]
fn arrows_move_and_space_ticks(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);

    app.press("down");
    app.press("space");

    assert!(!ticked(&mut app, STYLE));
    app.press("up");
    app.press("space");
    assert!(ticked(&mut app, LOGO));
}

#[gpui_kit::test]
fn after_an_upload_the_folders_are_equal(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("assets/logo.svg", "<svg/>");
    let mut app = compared(&world, cx);
    app.click("compare-upload");
    app.wait();

    app.click("compare");
    app.wait();
    // Only the file that never was on this PC is left.
    assert_eq!(app.count("compare-row"), 1);
    app.click(("compare-row", 0_usize));
    app.click("compare-delete");
    app.click("dialog-confirm");
    app.wait();

    assert!(app.has("compare-equal"));
    app.click("compare-close");
    assert!(!app.has("compare-equal"));
}

#[gpui_kit::test]
fn cancel_stops_a_running_comparison(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    world.server().slow_lists.store(true, Ordering::Relaxed);
    app.click("compare");
    app.wait();
    assert!(app.has("compare-running"));

    app.click("compare-cancel");

    assert!(!app.has("compare-running"));
    world.server().release();
    app.wait();
    assert!(!app.has("compare-table"), "nothing comes back");
}

#[gpui_kit::test]
fn a_failed_comparison_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    world.server().lists_fail.store(true, Ordering::Relaxed);
    app.click("compare");
    app.wait();
    assert!(app.has("compare-failed"));

    world.server().lists_fail.store(false, Ordering::Relaxed);
    app.click("compare-retry");
    app.wait();

    assert_eq!(app.count("compare-row"), 5);
}

#[gpui_kit::test]
fn the_status_bar_offers_to_check_the_folders_below(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    world.write_local("assets/new.svg", "<svg/>");
    let mut app = connected(&world, cx);

    app.click("check-subfolders");
    app.wait();

    assert!(app.has("compare-table"));
}

#[gpui_kit::test]
fn f6_opens_and_escape_gives_the_keys_back_to_the_files(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.click(("local-files", 0_usize));
    app.press("f6");
    app.wait();

    // Keys of the window wait while the view is open.
    app.press("ctrl-t");
    assert!(!app.has(("tab", 1_usize)));
    app.press("escape");

    assert!(!app.has("compare-table"));
    app.press("f6");
    app.wait();
    assert!(app.has("compare-table"), "the list had the keyboard again");
}

/// Uploads `world` and opens the comparison again while the server still holds the files.
fn compared_during_the_upload<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = compared(world, cx);
    app.click("compare-upload");
    app.click("compare");
    app.wait();
    app
}

#[gpui_kit::test]
fn files_being_uploaded_cannot_be_ticked(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared_during_the_upload(&world, cx);

    app.click(("compare-row", INDEX));
    app.click("compare-all");

    let ticks = [LOGO, STYLE, INDEX, NEW, OLD].map(|line| ticked(&mut app, line));
    assert_eq!(ticks, [false; 5]);
    assert!(!app.offers("compare-upload"), "nothing is left to send");
    // The upload still reads from the folders, which go with the test.
    world.server().release();
    app.wait();
}

#[gpui_kit::test]
fn a_file_leaves_the_comparison_when_it_has_arrived(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared_during_the_upload(&world, cx);

    world.server().release();
    app.wait();

    assert_eq!(
        app.count("compare-row"),
        2,
        "only what the server has alone"
    );
}

#[gpui_kit::test]
fn a_file_that_did_not_arrive_can_be_ticked_again(cx: &mut TestAppContext) {
    let world = world();
    let refused = &world.server().refused;
    refused.lock().unwrap().insert("index.html".to_owned());
    let mut app = compared_during_the_upload(&world, cx);

    world.server().release();
    app.wait();
    // Lines by now: assets/logo.svg, index.html, old.txt.
    app.click(("compare-row", 1_usize));

    assert_eq!(app.count("compare-row"), 3);
    assert_eq!(label(&mut app, "compare-upload"), "1 hochladen");
}

#[gpui_kit::test]
fn escape_still_closes_once_the_last_line_is_gone(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared_during_the_upload(&world, cx);
    world.server().release();
    app.wait();
    // Lines by now: assets/logo.svg and old.txt, both only on the server.
    app.click(("compare-row", 0_usize));
    app.click(("compare-row", 1_usize));
    app.click("compare-delete");
    app.click("dialog-confirm");
    app.wait();
    assert!(app.has("compare-equal"));

    app.press("escape");

    assert!(!app.has("compare-equal"));
}

#[gpui_kit::test]
fn pulling_down_the_ticks_gives_every_line_what_the_first_one_becomes(cx: &mut TestAppContext) {
    let world = world();
    let mut app = compared(&world, cx);
    let tick = |app: &mut App<'_>, line: usize| {
        let row = app
            .cx
            .update(|window, _| window.find(("compare-row", line)).bounds());
        point(row.left() + px(18.), row.center().y)
    };
    let ticks = |app: &mut App<'_>| [LOGO, STYLE, INDEX, NEW, OLD].map(|line| ticked(app, line));
    let pull = |app: &mut App<'_>, from: usize, to: usize| {
        let (from, to) = (tick(app, from), tick(app, to));
        app.cx
            .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        app.settle();
        app.cx
            .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        app.settle();
        to
    };

    // Started on a ticked line, the pull takes the ticks away.
    let end = pull(&mut app, STYLE, OLD);
    app.cx
        .simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    app.settle();
    assert_eq!(ticks(&mut app), [false; 5]);

    let end = pull(&mut app, LOGO, INDEX);
    assert_eq!(ticks(&mut app), [true, true, true, false, false]);
    app.press("escape");
    app.cx
        .simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    app.settle();
    assert_eq!(ticks(&mut app), [false; 5]);
    assert!(app.has("compare-again"), "Escape only ended the pull");
}

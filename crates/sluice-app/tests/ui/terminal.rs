//! The terminal below the files.

use std::sync::atomic::Ordering;

use crate::common::{App, World};
use gpui_kit::{
    ClipboardItem, Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px,
    test::TestWindowExt,
};

const WEB: (&str, usize) = ("nav-server", 0);
const DB: (&str, usize) = ("nav-server", 1);
const FIRST: (&str, usize) = ("tab", 0);

/// Two servers ready to connect.
fn world() -> World {
    let world = World::new();
    world.seed_two_accounts();
    world
}

/// Connected to `web`, with the terminal open and the keyboard in it.
fn terminal<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app.press("ctrl-ö");
    app
}

/// A point on the first line of the grid, this far from its left edge.
fn first_line(app: &mut App, x: f32) -> Point<Pixels> {
    let grid = app
        .cx
        .update(|window, _| window.find("terminal-grid").bounds());
    point(grid.left() + px(x), grid.top() + px(8.))
}

/// The text the first line of the terminal shows, read by selecting and copying it.
fn first_line_text(app: &mut App) -> String {
    let (from, to) = (first_line(app, 1.), first_line(app, 500.));
    app.cx
        .simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    app.cx
        .simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    app.cx
        .simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    app.settle();
    app.press("ctrl-shift-c");
    clipboard(app)
}

fn clipboard(app: &App) -> String {
    let item = app.cx.read_from_clipboard();
    item.and_then(|item| item.text()).unwrap_or_default()
}

fn copy_to_clipboard(app: &mut App, text: &str) {
    app.cx
        .write_to_clipboard(ClipboardItem::new_string(text.into()));
}

fn type_text(app: &mut App, text: &str) {
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

#[gpui_kit::test]
fn the_shell_starts_when_the_terminal_is_first_opened(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    assert!(!app.offers("nav-terminal"), "not connected yet");
    app.click(WEB);
    assert_eq!(world.server().shells.count(), 0);

    app.click("nav-terminal");

    assert_eq!(world.server().shells.count(), 1);
    let size = world.server().shells.size(0);
    assert!(size.columns > 80 && size.rows >= 4, "{size:?}");
}

#[gpui_kit::test]
fn shows_what_the_shell_writes_and_sends_what_is_typed(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    world.server().shells.show(0, "deploy@web:~$ ");
    app.settle();
    type_text(&mut app, "ls");
    app.press("enter");
    app.press("up");

    assert_eq!(world.server().shells.typed(0), "ls\r\x1b[A");
    assert_eq!(first_line_text(&mut app), "deploy@web:~$");
}

#[gpui_kit::test]
fn keys_of_the_window_go_to_the_shell(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    for key in [
        "ctrl-w", "ctrl-t", "ctrl-s", "ctrl-u", "f5", "tab", "escape",
    ] {
        app.press(key);
    }

    assert_eq!(app.count("tab"), 1);
    assert_eq!(
        world.server().shells.typed(0),
        "\x17\x14\x13\x15\x1b[15~\t\x1b"
    );
}

#[gpui_kit::test]
fn the_terminal_key_leads_there_and_closes_it(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click(("remote-files", 0_usize));
    app.press("ctrl-ö");
    type_text(&mut app, "a");
    assert_eq!(
        world.server().shells.typed(0),
        "a",
        "the keyboard is back in it"
    );

    app.press("ctrl-ö");
    assert!(!app.has("terminal-grid"));
    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2, "the keys are the window's again");
}

#[gpui_kit::test]
fn a_paste_with_line_breaks_asks_first(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    copy_to_clipboard(&mut app, "cd /srv\nrm -r *\n");

    app.press("ctrl-shift-v");
    app.click("dialog-cancel");
    assert_eq!(world.server().shells.typed(0), "");

    app.press("ctrl-shift-v");
    app.click("dialog-confirm");
    assert_eq!(world.server().shells.typed(0), "cd /srv\rrm -r *\r");
}

#[gpui_kit::test]
fn a_single_line_is_pasted_at_once_and_marked_where_wanted(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    // The shell asks to be told what is pasted.
    world.server().shells.show(0, "\x1b[?2004h");
    app.settle();
    copy_to_clipboard(&mut app, "uptime");

    app.press("ctrl-shift-v");

    assert_eq!(world.server().shells.typed(0), "\x1b[200~uptime\x1b[201~");
}

#[gpui_kit::test]
fn a_click_with_ctrl_opens_an_address(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    world.server().shells.show(0, "https://example.com/status");
    app.settle();
    let at = first_line(&mut app, 30.);

    app.cx.simulate_click(at, Modifiers::default());
    assert_eq!(app.cx.opened_url(), None);
    app.cx.simulate_click(at, Modifiers::control());

    assert_eq!(
        app.cx.opened_url().as_deref(),
        Some("https://example.com/status")
    );
}

#[gpui_kit::test]
fn every_tab_has_a_shell_that_runs_on_behind(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click(DB);
    assert_eq!(
        world.db().shells.count(),
        1,
        "its terminal is on screen at once"
    );
    world.server().shells.show(0, "still here");
    app.settle();
    app.click(FIRST);

    assert_eq!(world.server().shells.count(), 1);
    assert_eq!(first_line_text(&mut app), "still here");
}

#[gpui_kit::test]
fn ctrl_tab_from_a_terminal_stays_in_one(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    app.click(DB);
    app.click("terminal-grid");

    app.press("ctrl-tab");
    type_text(&mut app, "w");

    assert_eq!(world.server().shells.typed(0), "w");
    assert_eq!(world.db().shells.typed(0), "");
}

#[gpui_kit::test]
fn closing_the_tab_closes_its_shell(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click(("close-tab", 0_usize));

    assert!(world.server().shells.is_closed(0));
}

#[gpui_kit::test]
fn disconnecting_ends_the_shell_and_shows_the_transfers(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.right_click(FIRST);
    app.choose("Verbindung trennen");

    assert!(world.server().shells.is_closed(0));
    assert!(!app.has("terminal-grid"));
    assert!(!app.has("dock-terminal"));
    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2, "the keyboard is not lost");
}

#[gpui_kit::test]
fn an_ended_shell_can_be_started_again(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    world.server().shells.end(0);
    app.settle();
    assert!(app.has("shell-new"));
    app.press("enter");

    assert_eq!(world.server().shells.count(), 2);
    assert!(!app.has("shell-new"));
}

#[gpui_kit::test]
fn a_refused_shell_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world();
    world.server().shells.refused.store(true, Ordering::Relaxed);
    let mut app = terminal(&world, cx);
    assert!(app.has("shell-retry"));

    world
        .server()
        .shells
        .refused
        .store(false, Ordering::Relaxed);
    app.click("shell-retry");

    assert_eq!(world.server().shells.count(), 1);
    assert!(!app.has("shell-retry"));
}

#[gpui_kit::test]
fn the_transfers_stay_one_click_away(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click("dock-transfers");
    assert!(!app.has("terminal-grid"));
    app.click("dock-terminal");

    assert!(app.has("terminal-grid"));
    assert_eq!(world.server().shells.count(), 1);
}

const HERE: &str = "Terminal hier öffnen";
const ASSETS: (&str, usize) = ("remote-files", 0);
const INDEX: (&str, usize) = ("remote-files", 1);

/// Asks for the terminal in the folder of a server row, or for the folder on screen.
fn open_here(app: &mut App, row: (&'static str, usize)) {
    app.right_click(row);
    app.choose_advanced(HERE);
}

#[gpui_kit::test]
fn a_new_shell_starts_in_the_picked_folder_and_takes_the_keyboard(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);

    open_here(&mut app, ASSETS);
    type_text(&mut app, "ls");

    let shells = &world.server().shells;
    assert_eq!(shells.folder(0).as_deref(), Some("/srv/assets"));
    assert_eq!(shells.typed(0), "ls");
}

#[gpui_kit::test]
fn a_running_terminal_gets_the_line_without_enter(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    assert_eq!(world.server().shells.folder(0), None);

    open_here(&mut app, ASSETS);

    let shells = &world.server().shells;
    assert_eq!(shells.typed(0), "cd '/srv/assets'");
    assert_eq!(shells.count(), 1);
    assert!(app.has("said"), "it says that Enter is missing");
}

#[gpui_kit::test]
fn a_file_means_the_folder_on_screen_also_from_the_search(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);
    app.click(WEB);

    open_here(&mut app, INDEX);
    assert_eq!(world.server().shells.folder(0).as_deref(), Some("/srv"));

    app.click(ASSETS);
    app.press("ctrl-k");
    type_text(&mut app, "terminal hier");
    app.press("enter");

    assert_eq!(world.server().shells.typed(0), "cd '/srv/assets'");
}

#[gpui_kit::test]
fn an_ended_shell_is_followed_by_one_in_the_folder(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    world.server().shells.end(0);
    app.settle();

    open_here(&mut app, ASSETS);

    let shells = &world.server().shells;
    assert_eq!(shells.count(), 2);
    assert_eq!(shells.folder(1).as_deref(), Some("/srv/assets"));
}

#[gpui_kit::test]
fn a_shell_that_could_not_start_there_says_so(cx: &mut TestAppContext) {
    let world = world();
    world
        .server()
        .shells
        .ignores_folders
        .store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click(WEB);

    open_here(&mut app, ASSETS);

    assert!(first_line_text(&mut app).starts_with("Der Ordner ließ sich nicht öffnen"));
}

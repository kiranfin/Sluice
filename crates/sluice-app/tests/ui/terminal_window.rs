//! The terminal at the side of the files and in a window of its own.

use crate::common::{App, World};
use gpui_kit::{
    ClipboardItem, Pixels, TestAppContext, VisualContext as _, VisualTestContext,
    test::TestWindowExt,
};

const WEB: (&str, usize) = ("nav-server", 0);
const DB: (&str, usize) = ("nav-server", 1);
const FIRST: (&str, usize) = ("tab", 0);

/// Two servers ready to connect.
fn world() -> World {
    let world = World::new();
    world.seed_two_accounts();
    world.server().add_file("/srv/index.html");
    world.write_local("note.txt", "note");
    world
}

/// Connected to `web`, with the terminal open and the keyboard in it.
fn terminal<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app.press("ctrl-ö");
    app
}

fn type_text(app: &mut App, text: &str) {
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

fn left_of(app: &mut App, id: impl Into<gpui_kit::ElementId>) -> Pixels {
    let id = id.into();
    app.cx.update(|window, _| window.find(id).bounds().left())
}

fn windows(app: &App) -> usize {
    app.cx.windows().len()
}

/// The terminal window, as something a test can click and type in.
fn other_window(app: &App) -> VisualTestContext {
    let main = app.cx.window_handle();
    let other = app.cx.windows().into_iter().find(|&w| w != main).unwrap();
    VisualTestContext::from_window(other, app.cx)
}

/// Does something in the terminal window.
fn there<T>(app: &mut App, act: impl FnOnce(&mut App) -> T) -> T {
    let mut other = other_window(app);
    let mut window = App { cx: &mut other };
    window.settle();
    let result = act(&mut window);
    app.settle();
    result
}

fn is_active(app: &mut App) -> bool {
    app.cx.update(|window, _| window.is_window_active())
}

#[gpui_kit::test]
fn the_terminal_moves_beside_the_files_with_its_shell(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    type_text(&mut app, "a");

    app.click("terminal-to-right");
    type_text(&mut app, "b");
    assert!(app.has("close-queue"), "the transfers are below again");
    let right = left_of(&mut app, "terminal-grid");
    assert!(right > left_of(&mut app, ("remote-files", 0_usize)));

    app.click("terminal-to-left");
    type_text(&mut app, "c");
    let left = left_of(&mut app, "terminal-grid");
    assert!(left < left_of(&mut app, ("local-files", 0_usize)));
    assert!(app.has("close-queue"));

    assert_eq!(world.server().shells.count(), 1);
    assert_eq!(world.server().shells.typed(0), "abc");
    assert_eq!(App::saved_setting(&world, "/layout/terminal_place"), "Left");

    app.drag_by(("split-terminal", 1_usize), 80., 0.);
    app.wait();
    let share = App::saved_setting(&world, "/layout/terminal_share");
    assert!(share.as_u64().is_some_and(|share| share > 350), "{share}");

    app.click("close-terminal");
    assert!(!app.has("terminal-grid"));
}

#[gpui_kit::test]
fn the_menu_of_the_terminal_and_the_settings_choose_its_place(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.right_click("terminal-grid");
    app.choose("Rechts anzeigen");
    type_text(&mut app, "x");
    assert_eq!(
        App::saved_setting(&world, "/layout/terminal_place"),
        "Right"
    );
    assert_eq!(world.server().shells.typed(0), "x");

    // With the keyboard in the terminal the key would go to the shell.
    app.click(("remote-files", 0_usize));
    app.press("ctrl-,");
    app.click(("settings-page", 1_usize));
    app.click("choice-terminal");
    app.press("up");
    app.press("up");
    app.press("enter");
    app.click("settings-close");

    assert_eq!(
        App::saved_setting(&world, "/layout/terminal_place"),
        "Bottom"
    );
    assert!(app.has("dock-terminal") && app.has("terminal-grid"));
    assert_eq!(world.server().shells.count(), 1);
}

#[gpui_kit::test]
fn a_detached_terminal_keeps_its_shell_and_its_keys(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click("terminal-detach");
    assert_eq!(windows(&app), 2);
    assert!(!app.has("terminal-grid"), "it left the main window");

    there(&mut app, |window| {
        type_text(window, "ls");
        window.press("ctrl-w");
        window.press("ctrl-t");
    });
    assert_eq!(world.server().shells.typed(0), "ls\x17\x14");
    assert_eq!(app.count("tab"), 1);

    // The key of the terminal leads to its window and back.
    app.press("ctrl-ö");
    assert!(there(&mut app, is_active));
    there(&mut app, |window| window.press("ctrl-ö"));
    assert!(is_active(&mut app));

    app.click(DB);
    assert!(app.has("terminal-grid"), "the other tab has its own below");
    app.click(FIRST);
    assert!(!app.has("terminal-grid"));

    there(&mut app, |window| {
        window.cx.update(|window, _| window.remove_window());
    });
    assert_eq!(windows(&app), 1);
    assert!(app.has("terminal-grid"), "it is back");
    assert_eq!(world.server().shells.count(), 1);
}

#[gpui_kit::test]
fn a_detached_terminal_comes_forward_for_a_folder(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    app.click("terminal-detach");
    app.cx.update(|window, _| window.activate_window());
    app.settle();

    app.right_click(("remote-files", 0_usize));
    app.choose_advanced("Terminal hier öffnen");

    assert!(there(&mut app, is_active));
    assert_eq!(world.server().shells.typed(0), "cd '/srv/assets'");
    assert_eq!(windows(&app), 2);
}

#[gpui_kit::test]
fn docking_brings_the_terminal_back_with_the_keyboard(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);

    app.click("menu-view");
    app.choose("Terminal in eigenem Fenster");
    app.click(DB);
    // The window is gone after the click, so there is nothing left to draw in it.
    there(&mut app, |window| {
        window
            .cx
            .update(|window, cx| window.click("terminal-dock", cx));
    });

    assert_eq!(windows(&app), 1);
    type_text(&mut app, "d");
    assert_eq!(
        world.server().shells.typed(0),
        "d",
        "its tab is in front again"
    );
}

#[gpui_kit::test]
fn a_paste_in_the_terminal_window_is_asked_about_there(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    app.click("terminal-detach");
    app.cx
        .write_to_clipboard(ClipboardItem::new_string("a\nb\n".into()));

    there(&mut app, |window| {
        window.press("ctrl-shift-v");
        assert!(window.has("dialog-confirm"));
    });
    assert!(!app.has("dialog-confirm"));
    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2, "the main window is not held up");
    there(&mut app, |window| window.click("dialog-confirm"));

    assert_eq!(world.server().shells.typed(0), "a\rb\r");
}

#[gpui_kit::test]
fn the_window_stays_without_a_connection_and_closes_with_its_tab(cx: &mut TestAppContext) {
    let world = world();
    let mut app = terminal(&world, cx);
    app.click("terminal-detach");

    app.right_click(FIRST);
    app.choose("Verbindung trennen");
    assert!(world.server().shells.is_closed(0));
    assert_eq!(windows(&app), 2);

    app.click(WEB);
    app.wait();
    there(&mut app, |window| {
        window.wait();
    });
    assert_eq!(
        world.server().shells.count(),
        2,
        "a new shell in the window"
    );

    app.click(("close-tab", 0_usize));
    assert_eq!(windows(&app), 1);
    assert!(world.server().shells.is_closed(1));
}

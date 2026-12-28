//! The five ways through the app without a mouse.

use std::fs;

use crate::common::{self, App, PASSWORD, World};
use gpui_kit::{ElementId, Rgba, TestAppContext, test::TestWindowExt as _};

/// The page of the settings with the keys.
const KEY_PAGE: usize = 4;
/// The row of upload on that page.
const UPLOAD: usize = 2;

/// A linked pair: `index.html` differs, `new.txt` only exists here.
pub(crate) fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    fs::create_dir_all(world.site().join("assets")).unwrap();
    world.write_local("index.html", "<h1>changed</h1>");
    world.write_local("new.txt", "new");
    world
}

/// Connected to `web` with the keyboard alone; it starts on the files of this PC.
pub(crate) fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.press("enter");
    app.wait();
    app
}

/// The path of the selected entry, as Ctrl+P copies it.
pub(crate) fn chosen(app: &mut App) -> String {
    app.press("ctrl-p");
    let item = app.cx.read_from_clipboard();
    item.and_then(|item| item.text()).unwrap_or_default()
}

/// Presses Tab until the keyboard is on `id`.
fn tab_to(app: &mut App, id: impl Into<ElementId>) {
    let id = id.into();
    for _ in 0..40 {
        if app.has_keyboard(id.clone()) {
            return;
        }
        app.press("tab");
    }
    panic!("Tab never reaches {id}");
}

pub(crate) fn type_text(app: &mut App, text: &str) {
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

#[gpui_kit::test]
fn a_server_is_chosen_and_the_password_entered(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.secrets.0.lock().unwrap().clear();

    let mut app = connected(&world, cx);
    assert!(app.asks_for_secret());
    type_text(&mut app, PASSWORD);
    app.press("enter");
    app.wait();

    assert!(app.has(("remote-files", 0_usize)));
    app.press("ctrl-2");
    app.press("down");
    assert!(chosen(&mut app).starts_with("/srv/"), "the list takes keys");
}

#[gpui_kit::test]
fn several_files_are_uploaded_and_the_question_answered(cx: &mut TestAppContext) {
    let world = world();
    world.server().touch_later("/srv/index.html");
    let mut app = connected(&world, cx);

    // The second and third row: `index.html` and `new.txt`.
    let select_and_upload = |app: &mut App| {
        app.press("ctrl-1");
        app.press("home");
        app.press("down");
        app.press("shift-down");
        app.press("ctrl-u");
    };
    select_and_upload(&mut app);
    assert!(app.has("dialog-confirm"), "the newer file is asked about");
    assert!(app.has_keyboard("dialog-cancel"), "on the safe button");
    app.press("enter");
    assert_eq!(world.server().size("/srv/index.html"), Some(100));
    assert_eq!(world.server().size("/srv/new.txt"), None);

    select_and_upload(&mut app);
    app.press("shift-tab");
    assert!(app.has_keyboard("dialog-confirm"));
    app.press("enter");
    app.wait();

    assert_eq!(world.server().size("/srv/index.html"), Some(16));
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

#[gpui_kit::test]
fn a_file_is_edited_saved_put_away_and_brought_back(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.press("ctrl-2");
    app.press("end");
    app.press("f4");
    app.wait();
    assert!(app.has("editor-save"));
    type_text(&mut app, "new");
    app.press("ctrl-s");
    app.wait();
    app.press("escape");
    assert!(app.has("editor-back"));

    app.press("ctrl-e");
    assert!(app.has("editor-save"));
}

#[gpui_kit::test]
fn folders_are_compared_one_file_unticked_and_the_rest_uploaded(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    app.press("f6");
    app.wait();
    // The first line is what only the server has, the second is `index.html`.
    app.press("down");
    app.press("space");
    tab_to(&mut app, "compare-upload");
    app.press("enter");
    app.wait();

    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
    assert_eq!(world.server().size("/srv/index.html"), Some(100));
}

#[gpui_kit::test]
fn theme_language_and_a_key_are_changed(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let before = background(&mut app);

    app.press("ctrl-,");
    // From the first page past the other four to the fields of the page: language, theme.
    for _ in 0..6 {
        app.press("tab");
    }
    app.press("down");
    app.press("down");
    app.press("enter");
    assert_ne!(background(&mut app), before, "another theme");
    app.press("shift-tab");
    for key in ["down", "down", "down", "enter"] {
        app.press(key);
    }
    assert!(world.saved("settings.json").contains("English"));

    tab_to(&mut app, ("settings-page", KEY_PAGE));
    app.press("enter");
    tab_to(&mut app, ("key", UPLOAD));
    app.press("enter");
    app.press("ctrl-j");
    app.press("escape");
    assert!(!app.has("settings-close"));

    app.press("ctrl-1");
    app.press("end");
    app.press("ctrl-j");
    app.wait();
    assert_eq!(world.server().size("/srv/new.txt"), Some(3));
}

fn background(app: &mut App<'_>) -> Rgba {
    app.cx
        .update(|_, cx| sluice_app::theme::current(cx).colors.bg)
}

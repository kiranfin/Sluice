//! Several files in the editor: their tabs, putting the editor away and closing them.

use std::sync::atomic::Ordering;

use gpui_kit::{ElementId, Modifiers, TestAppContext, test::TestWindowExt as _};

use crate::common::{App, World};
use crate::editor::{connected, copies, edit, input, retype_all, world};
use crate::editor_safety::{drafts, pause};

/// Rows of the server column: the folder first, then the files by name.
const A: usize = 1;
const B: usize = 2;

const A_PATH: &str = "/srv/a.txt";
const B_PATH: &str = "/srv/b.txt";

fn two_files() -> World {
    let world = world(b"conf");
    world.server().write(A_PATH, b"alpha");
    world.server().write(B_PATH, b"beta");
    world
}

/// Opens both files, `b.txt` in front.
fn both<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = connected(world, cx);
    edit(&mut app, A);
    app.press("escape");
    edit(&mut app, B);
    app
}

fn label(app: &mut App, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

/// Types at the end of the text in front.
fn append(app: &mut App, text: &str) {
    app.press("ctrl-end");
    input(app, text);
}

#[gpui_kit::test]
fn each_tab_keeps_its_text_its_search_and_its_history(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);
    assert_eq!(app.count("editor-tab"), 2);

    append(&mut app, "!");
    app.press("ctrl-shift-tab");
    append(&mut app, "?");
    app.press("ctrl-f");
    assert!(app.has("editor-next"));
    app.press("ctrl-tab");
    assert!(!app.has("editor-next"), "the search belongs to the first");
    app.press("ctrl-tab");
    assert!(app.has("editor-next"));
    app.press("escape");
    pause(&mut app);

    let mut kept = drafts(&world);
    kept.sort();
    assert_eq!(kept, ["alpha?", "beta!"], "each in its own file");
    app.click("editor-undo");
    app.press("ctrl-s");
    assert_eq!(world.server().content(A_PATH), b"alpha");
    app.click(("editor-tab", 1_usize));
    app.press("ctrl-s");
    assert_eq!(world.server().content(B_PATH), b"beta!");
}

#[gpui_kit::test]
fn a_tab_says_what_its_file_is_up_to(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);

    assert_eq!(
        label(&mut app, ("editor-tab", 1_usize)),
        "b.txt, web, /srv, gespeichert"
    );
    append(&mut app, "!");

    assert_eq!(
        label(&mut app, ("editor-tab", 1_usize)),
        "b.txt, web, /srv, nicht gespeichert"
    );
}

#[gpui_kit::test]
fn the_editor_can_be_put_away_while_an_upload_goes_on(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = connected(&world, cx);
    edit(&mut app, A);
    world.server().held.store(true, Ordering::Relaxed);
    retype_all(&mut app, "new");
    app.press("ctrl-s");

    app.press("escape");

    assert!(!app.has("editor-save"));
    assert!(app.has("editor-back"));
    assert!(app.has("editor-told"), "the upload is told");
    app.press("ctrl-t");
    assert_eq!(app.count("tab"), 2, "the keys are the window's again");
    app.press("ctrl-tab");
    world.server().release();
    app.settle();
    assert_eq!(world.server().content(A_PATH), b"new");

    app.press("ctrl-e");
    assert!(app.has("editor-save"));
    assert!(!app.has("editor-back"));
    app.click("editor-away");
    app.click("editor-back");
    assert!(app.has("editor-save"));
}

#[gpui_kit::test]
fn closing_one_tab_leaves_the_others(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);

    app.press("ctrl-w");

    assert_eq!(app.count("editor-tab"), 1);
    assert_eq!(app.count("tab"), 1, "not the connection");
    app.click(("close-editor-tab", 0_usize));
    assert!(!app.has("editor-save"));
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn closing_all_asks_once_and_keeps_what_did_not_arrive(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);
    append(&mut app, "!");
    app.press("ctrl-tab");
    append(&mut app, "?");
    world
        .server()
        .refused
        .lock()
        .unwrap()
        .insert("a.txt".into());

    app.click("editor-close");
    assert!(app.has("closing-files"));
    app.click("dialog-confirm");

    assert!(!app.has("closing-files"));
    assert_eq!(app.count("editor-tab"), 1, "only the failed one stays");
    assert_eq!(world.server().content(B_PATH), b"beta!");
    assert_eq!(world.server().content(A_PATH), b"alpha");
}

#[gpui_kit::test]
fn closing_all_can_throw_the_changes_away(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);
    append(&mut app, "!");
    pause(&mut app);

    app.click("editor-close");
    app.click("dialog-cancel");
    assert_eq!(app.count("editor-tab"), 2);
    app.click("editor-close");
    app.click("dialog-discard");

    assert!(!app.has("editor-save"));
    assert_eq!(world.server().content(B_PATH), b"beta");
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn saving_all_asks_for_utf_8_about_the_file_that_needs_it(cx: &mut TestAppContext) {
    let world = two_files();
    world.server().write(A_PATH, b"gr\xfc\xdf");
    let mut app = both(&world, cx);
    append(&mut app, "!");
    app.press("ctrl-tab");
    append(&mut app, "→");
    app.press("ctrl-tab");

    app.click("editor-close");
    app.click("dialog-confirm");
    assert_eq!(app.count("editor-tab"), 1);
    app.click("dialog-confirm");

    assert_eq!(world.server().content(A_PATH), "grüß→".as_bytes());
    assert_eq!(world.server().content(B_PATH), b"beta!");
    assert!(!app.has("editor-save"));
}

#[gpui_kit::test]
fn trouble_that_nobody_sees_is_named_with_a_way_to_it(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = connected(&world, cx);
    edit(&mut app, A);
    world.server().held.store(true, Ordering::Relaxed);
    retype_all(&mut app, "new");
    app.press("ctrl-s");
    app.press("escape");
    world.server().lost.store(true, Ordering::Relaxed);
    world.server().release();
    app.settle();

    app.click("editor-show");

    assert!(app.has("editor-resend"));
}

#[gpui_kit::test]
fn a_save_without_the_right_is_told_as_not_arrived(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = connected(&world, cx);
    edit(&mut app, A);
    world
        .server()
        .refused
        .lock()
        .unwrap()
        .insert("a.txt".into());
    append(&mut app, "!");
    app.press("ctrl-s");
    app.press("escape");

    assert_eq!(
        label(&mut app, "editor-told"),
        "a.txt ist nicht auf web angekommen"
    );
}

/// Selects the rows from the first to `last`.
fn select_to(app: &mut App, last: usize) {
    app.click(("remote-files", 1_usize));
    app.click_with(("remote-files", last), Modifiers::shift());
}

#[gpui_kit::test]
fn several_selected_files_open_together_but_not_more_than_ten(cx: &mut TestAppContext) {
    let world = world(b"conf");
    for number in 1..=12 {
        world
            .server()
            .write(&format!("/srv/f{number:02}.txt"), b"x");
    }
    let mut app = connected(&world, cx);

    select_to(&mut app, 12);
    app.press("f4");

    assert_eq!(app.count("editor-tab"), 10);
    assert_eq!(
        label(&mut app, "editor-said"),
        "Sluice öffnet höchstens 10 Dateien auf einmal. 2 blieben zu."
    );
}

#[gpui_kit::test]
fn enter_opens_every_selected_file(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = connected(&world, cx);

    select_to(&mut app, B);
    app.press("enter");

    assert_eq!(app.count("editor-tab"), 2);
}

#[gpui_kit::test]
fn a_download_takes_the_file_of_the_tab_not_the_selected_one(cx: &mut TestAppContext) {
    let world = two_files();
    world.server().write(B_PATH, b"\0\x01\x02");
    let mut app = connected(&world, cx);
    edit(&mut app, B);
    app.press("escape");
    edit(&mut app, A);

    app.press("ctrl-tab");
    app.click("editor-download");
    app.wait();

    assert!(world.site().join("b.txt").exists());
    assert!(!world.site().join("a.txt").exists());
    assert_eq!(app.count("editor-tab"), 1);
}

#[gpui_kit::test]
fn each_file_above_the_limit_is_asked_about(cx: &mut TestAppContext) {
    let world = two_files();
    for path in [A_PATH, B_PATH] {
        let mut node = world.server().node(path).unwrap();
        node.size = 11 * 1024 * 1024;
        world.server().put(path, node);
    }
    let mut app = connected(&world, cx);

    select_to(&mut app, B);
    app.press("f4");
    app.click("dialog-cancel");
    assert!(app.has("editor-outside"), "the second one");
    app.click("dialog-cancel");

    assert!(!app.has("editor-outside"));
}

/// The names on the tabs, from the left.
fn files(app: &mut App) -> Vec<String> {
    (0..app.count("editor-tab"))
        .map(|index| label(app, ("editor-tab", index)))
        .map(|label| label.split(',').next().unwrap_or_default().to_owned())
        .collect()
}

#[gpui_kit::test]
fn editor_tabs_are_put_in_another_order_and_keep_their_text(cx: &mut TestAppContext) {
    let world = two_files();
    let mut app = both(&world, cx);
    append(&mut app, "!");
    assert_eq!(files(&mut app), ["a.txt", "b.txt"]);

    app.drag(("editor-tab", 1_usize), ("editor-tab", 0_usize));
    assert_eq!(files(&mut app), ["b.txt", "a.txt"]);
    app.press("ctrl-shift-pagedown");
    assert_eq!(files(&mut app), ["a.txt", "b.txt"]);
    app.press("ctrl-shift-pageup");
    assert_eq!(files(&mut app), ["b.txt", "a.txt"]);

    app.press("ctrl-s");
    assert_eq!(world.server().content(B_PATH), b"beta!");
}

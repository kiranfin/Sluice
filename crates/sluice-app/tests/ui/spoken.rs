//! What a screen reader is told: rows with all they show, the text of questions, and a
//! name for everything that can be used.

use crate::common;
use crate::keyboard::{connected, world};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use sluice_core::UiLanguage;

/// The rows of this PC in [`world`]: the folder, then by name.
const ASSETS: usize = 0;
const INDEX: usize = 1;

fn row(app: &mut common::App<'_>, row: usize) -> (String, Option<bool>) {
    app.cx.update(|window, _| {
        let row = window.find(("local-files", row));
        (row.label().unwrap_or_default().to_owned(), row.selected())
    })
}

#[gpui_kit::test]
fn a_row_says_all_it_shows_and_whether_it_is_selected(cx: &mut TestAppContext) {
    let world = world();
    world.server().touch_later("/srv/index.html");
    let mut app = connected(&world, cx);

    let (folder, _) = row(&mut app, ASSETS);
    assert!(folder.starts_with("assets, Ordner, "), "{folder}");
    let (file, selected) = row(&mut app, INDEX);
    assert!(file.starts_with("index.html, 16 B, Heute"), "{file}");
    assert!(file.ends_with(", Server neuer"), "{file}");
    assert_eq!(selected, Some(false));

    app.click(("local-files", INDEX));
    assert_eq!(row(&mut app, INDEX).1, Some(true));
}

#[gpui_kit::test]
fn the_sentence_of_a_row_follows_the_language(cx: &mut TestAppContext) {
    let mut world = world();
    world.windows_speaks = UiLanguage::English;
    world.write_local(".env", "secret");
    let mut app = connected(&world, cx);
    app.press("ctrl-h");

    let said: Vec<String> = (0..app.count("local-files"))
        .map(|index| row(&mut app, index).0)
        .collect();
    assert!(said[ASSETS].starts_with("assets, Folder, "), "{said:?}");
    let hidden = said.iter().find(|line| line.starts_with(".env, "));
    assert!(
        hidden.is_some_and(|line| line.ends_with(", hidden")),
        "{said:?}"
    );
}

#[gpui_kit::test]
fn the_row_under_the_keys_is_what_is_read(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.listen();

    app.press("home");
    app.press("down");
    let read = app.read_now();
    assert!(read.starts_with("index.html, "), "{read}");

    // The other side answers for itself once the keys are there.
    app.press("ctrl-2");
    app.press("home");
    let read = app.read_now();
    assert!(
        read.starts_with("assets, Ordner"),
        "the server side: {read}"
    );
    app.press("down");
    let read = app.read_now();
    assert!(read.starts_with("index.html, "), "the server side: {read}");
    assert!(app.heard().says("Dieser PC"));
}

#[gpui_kit::test]
fn a_question_is_read_with_its_text(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.listen();

    app.press("ctrl-2");
    app.press("home");
    app.press("delete");

    let heard = app.heard();
    assert!(heard.says_part("keinen Papierkorb"), "{:?}", heard.texts());
    assert!(heard.has_dialog(), "{:?}", heard.texts());
}

#[gpui_kit::test]
fn everything_that_can_be_used_has_a_name(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    app.listen();

    let check = |app: &mut common::App<'_>, place: &str| {
        let nameless = app.heard().nameless();
        assert!(nameless.is_empty(), "{place}: {nameless:#?}");
    };
    check(&mut app, "files");
    for (keys, place) in [
        ("f1", "overview of the shortcuts"),
        ("ctrl-k", "search"),
        ("ctrl-s", "server manager"),
        ("ctrl-,", "settings"),
    ] {
        app.press(keys);
        app.wait();
        check(&mut app, place);
        app.press("escape");
        app.wait();
    }
    app.click("compare");
    app.wait();
    check(&mut app, "comparison");
}

#[gpui_kit::test]
fn a_grey_tool_says_what_it_needs(cx: &mut TestAppContext) {
    let world = common::World::new();
    world.seed_two_servers();
    let mut app = world.start(cx);
    app.listen();

    assert!(app.heard().describes("Erst mit einem Server verbinden"));
    assert!(app.heard().describes("Erst etwas auswählen"));
}

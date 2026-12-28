//! Further folder pairs, bookmarks and web addresses.

use std::{fs, path::PathBuf};

use crate::common::{self, App, World, server::Node};
use crate::helpers::names;
use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use serde_json::{Value, json};

const STAR: &str = "remote-star";

/// The folder on this PC that belongs to `/srv/blog`, with a file the server does not have.
fn blog(world: &World) -> PathBuf {
    let folder = world.site().with_file_name("blog");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("new.html"), "new").unwrap();
    folder
}

fn saved(world: &World) -> Value {
    serde_json::from_str(&world.saved("servers.json")).unwrap()
}

/// Changes the saved server, as a user or another window of Sluice would.
fn change(world: &World, field: &str, value: Value) {
    let mut servers = saved(world);
    servers[0][field] = value;
    world.seed("servers.json", &servers.to_string());
}

/// Connected to the linked server, whose profile also holds `extra`.
fn connected<'a>(world: &World, extra: &Value, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    for (field, value) in extra.as_object().unwrap() {
        change(world, field, value.clone());
    }
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn search(app: &mut App<'_>, text: &str) {
    app.press("ctrl-k");
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
    app.press("enter");
}

fn clipboard(app: &App<'_>) -> Option<String> {
    app.cx.read_from_clipboard().and_then(|item| item.text())
}

#[gpui_kit::test]
fn the_star_marks_a_folder_and_leads_back_to_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, &json!({}), cx);
    let top = names(&mut app, "remote-files");

    app.click(STAR);
    app.choose("Diesen Ordner merken");
    assert_eq!(saved(&world)[0]["bookmarks"], json!([{ "remote": "/srv" }]));

    app.double_click(("remote-files", 0_usize));
    assert_ne!(names(&mut app, "remote-files"), top);
    app.click(STAR);
    app.choose("/srv");
    assert_eq!(names(&mut app, "remote-files"), top);

    app.click(STAR);
    app.choose("Diesen Ordner nicht mehr merken");
    assert_eq!(saved(&world)[0]["bookmarks"], json!([]));
}

#[gpui_kit::test]
fn the_search_opens_a_bookmark_and_a_gone_one_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    let marks = json!([{ "remote": "/srv/assets" }, { "remote": "/srv/gone" }]);
    let mut app = connected(&world, &json!({ "bookmarks": marks }), cx);
    let top = names(&mut app, "remote-files");

    search(&mut app, "/srv/gone");
    assert!(app.has("dialog-title"), "it says the folder is gone");
    app.press("escape");
    assert_eq!(names(&mut app, "remote-files"), top);

    search(&mut app, "/srv/assets");
    assert_ne!(names(&mut app, "remote-files"), top);
}

#[gpui_kit::test]
fn a_further_pair_is_compared_and_opened_like_the_first(cx: &mut TestAppContext) {
    let world = World::new();
    let local = blog(&world);
    world.server().put("/srv/blog", Node::folder());
    let mut app = connected(&world, &json!({}), cx);

    app.click("local-path-edit");
    let typed = local.display().to_string();
    app.cx.update(|window, cx| window.input(&typed, cx));
    app.press("enter");
    search(&mut app, "blog");
    app.press("enter");
    assert!(!app.offers("upload-all"), "not linked yet");

    app.click(STAR);
    app.choose("Ordner verknüpfen");
    let pairs = &saved(&world)[0]["more_pairs"];
    assert_eq!(pairs[0]["name"], "blog");
    assert_eq!(pairs[0]["remote"], "/srv/blog");
    app.click("upload-all");
    app.wait();
    assert!(world.server().node("/srv/blog/new.html").is_some());

    app.click(STAR);
    app.choose("web");
    assert!(names(&mut app, "remote-files").contains(&"assets".to_owned()));
    app.click(STAR);
    app.choose("blog");
    assert_eq!(names(&mut app, "remote-files"), ["new.html"]);
    assert_eq!(names(&mut app, "local-files"), ["new.html"]);
}

#[gpui_kit::test]
fn the_web_address_of_an_entry_goes_to_the_clipboard(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().add_file("/srv/über uns.html");
    let address = json!({ "web_address": "https://a.test/" });
    let mut app = connected(&world, &address, cx);
    let row = names(&mut app, "remote-files")
        .iter()
        .position(|name| name == "über uns.html")
        .unwrap();

    app.right_click(("remote-files", row));
    app.choose("Webadresse kopieren");

    let copied = clipboard(&app);
    assert_eq!(
        copied.as_deref(),
        Some("https://a.test/%C3%BCber%20uns.html")
    );
}

#[gpui_kit::test]
fn without_a_web_address_nothing_is_offered_for_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, &json!({}), cx);

    search(&mut app, "webadresse");

    assert_eq!(clipboard(&app), None);
}

#[gpui_kit::test]
fn saving_the_form_keeps_folders_added_meanwhile(cx: &mut TestAppContext) {
    let world = World::new();
    let marks = json!([{ "remote": "/var/log" }, { "remote": "/etc" }]);
    let mut app = connected(&world, &json!({ "bookmarks": marks }), cx);
    app.click("nav-servers");

    // Another window links and marks while the form is open.
    change(
        &world,
        "bookmarks",
        json!([
            { "remote": "/var/log" }, { "remote": "/etc" }, { "remote": "/tmp" }
        ]),
    );
    change(
        &world,
        "more_pairs",
        json!([
            { "name": "blog", "local": r"C:\blog", "remote": "/srv/blog" }
        ]),
    );
    app.unfold_advanced();
    app.click(("mark-remove", 1_usize));
    app.click("save");

    let server = &saved(&world)[0];
    let kept = json!([{ "remote": "/var/log" }, { "remote": "/tmp" }]);
    assert_eq!(server["bookmarks"], kept);
    assert_eq!(server["more_pairs"][0]["name"], "blog");
}

#[gpui_kit::test]
fn the_form_removes_a_pair_and_refuses_a_wrong_web_address(cx: &mut TestAppContext) {
    let world = World::new();
    let pair = json!([{ "name": "blog", "local": r"C:\blog", "remote": "/srv/blog" }]);
    let mut app = connected(&world, &json!({ "more_pairs": pair }), cx);
    app.click("nav-servers");

    // Unfolding leaves the heading at the top, with the web address right below.
    app.scroll_form_down();
    app.click("advanced");
    app.fill("web-address", "example.net");
    app.click("save");
    assert_eq!(saved(&world)[0]["web_address"], Value::Null);
    assert!(app.has("save"), "still not saved");

    app.retype("web-address", "https://example.net");
    app.scroll_form_down();
    app.click("pair-remove");
    app.click("save");

    let server = &saved(&world)[0];
    assert_eq!(server["web_address"], "https://example.net");
    assert_eq!(server["more_pairs"], json!([]));
}

#[gpui_kit::test]
fn the_note_about_missing_pairs_wraps_inside_the_form(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.unfold_advanced();

    let form = app.room_right_of("server-form");
    assert!(app.room_right_of("no-pairs") >= form);
}

#[gpui_kit::test]
fn the_path_bar_leaves_out_folders_instead_of_cutting_their_names(cx: &mut TestAppContext) {
    let world = World::new();
    let long = ["a-rather-long-folder", "another-long-folder", "site"];
    let deep = long.iter().fold(blog(&world), |path, name| path.join(name));
    fs::create_dir_all(&deep).expect("the folders are made");
    let mut app = connected(&world, &json!({}), cx);
    app.resize(1100., 760.);

    app.click("local-path-edit");
    let typed = deep.display().to_string();
    app.cx.update(|window, cx| window.input(&typed, cx));
    app.press("enter");

    let last = deep.components().filter(|part| part.as_os_str() != r"\");
    let names: Vec<_> = last.map(|part| part.as_os_str().to_owned()).collect();
    let mut drawn = 0;
    for (index, name) in names.iter().enumerate() {
        // The test font gives every letter six tenths of the text size.
        let needed = f32::from(u16::try_from(name.len()).expect("a short name")) * 7.8;
        let width = app.cx.update(|window, _| {
            let step = window.try_find(("local-path", index))?;
            Some(f32::from(step.bounds().size.width))
        });
        // The ellipsis stands for a folder too and is narrower than its name.
        let Some(width) = width.filter(|width| *width > 24.) else {
            continue;
        };
        drawn += 1;
        assert!(width >= needed, "{name:?} is cut: {width} of {needed}");
    }
    assert!(drawn >= 1, "the current folder is there");
}

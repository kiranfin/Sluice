//! The filter above a list, jumping by typing and copying paths.

use std::time::Duration;

use crate::common::{self, App, World};
use gpui_kit::{Modifiers, TestAppContext, test::TestWindowExt as _};

/// The linked folders on screen: this PC with `names`, the server with `assets` and
/// `index.html`.
fn linked<'a>(world: &World, names: &[&str], cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    for name in names {
        world.write_local(name, "new");
    }
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

/// What the rows of a list are called, from the top.
pub(crate) fn names(app: &mut App<'_>, list: &'static str) -> Vec<String> {
    let count = app.count(list);
    app.cx.update(|window, _| {
        (0..count)
            // A row says its name first, then what stands behind it.
            .filter_map(|index| window.find((list, index)).label().map(str::to_owned))
            .map(|said| said.split(", ").next().unwrap_or_default().to_owned())
            .collect()
    })
}

/// The names of what is selected on this PC. Rows do not tell that to a test, so this asks
/// for their paths, which name the folder itself while nothing is selected.
pub(crate) fn chosen(world: &World, app: &mut App<'_>) -> Vec<String> {
    app.press("ctrl-k");
    write(app, "pfad kopieren");
    app.press("enter");
    let folder = world.site().display().to_string();
    let inside = format!("{folder}\\");
    let paths = clipboard(app);
    paths
        .lines()
        .filter_map(|path| path.strip_prefix(&inside).map(str::to_owned))
        .collect()
}

/// Types where the keyboard is.
fn write(app: &mut App<'_>, text: &str) {
    app.cx.update(|window, cx| window.input(text, cx));
    app.settle();
}

/// Makes this PC the column that keys apply to.
fn on_this_pc(app: &mut App<'_>) {
    app.click(("local-files", 0_usize));
    app.press("escape");
}

/// Opens the filter of this PC's list and types `text` into it.
fn filter(app: &mut App<'_>, text: &str) {
    on_this_pc(app);
    app.press("ctrl-f");
    write(app, text);
}

fn clipboard(app: &App<'_>) -> String {
    let item = app.cx.read_from_clipboard();
    item.and_then(|item| item.text()).unwrap_or_default()
}

#[gpui_kit::test]
fn a_filter_narrows_the_list_and_escape_closes_it_before_it_deselects(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt", "b.css", "c.txt"], cx);

    filter(&mut app, "TXT");
    assert_eq!(names(&mut app, "local-files"), ["a.txt", "c.txt"]);

    app.click(("local-files", 0_usize));
    app.press("escape");
    assert!(!app.has("local-filter"), "the first Escape closes it");
    assert_eq!(names(&mut app, "local-files").len(), 3);
    assert_eq!(chosen(&world, &mut app), ["a.txt"]);

    app.press("escape");
    assert_eq!(chosen(&world, &mut app), Vec::<String>::new());
}

#[gpui_kit::test]
fn escape_in_the_field_closes_it_and_hands_the_keyboard_to_the_list(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt", "b.css"], cx);

    filter(&mut app, "css");
    app.press("escape");

    assert!(!app.has("local-filter"));
    app.press("down");
    assert_eq!(chosen(&world, &mut app), ["a.txt"]);
}

#[gpui_kit::test]
fn a_filter_that_leaves_nothing_offers_to_clear_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt"], cx);

    filter(&mut app, "zzz");
    assert!(!app.has(("local-files", 0_usize)));

    app.click("local-filter-clear");
    assert!(!app.has("local-filter"));
    assert_eq!(names(&mut app, "local-files"), ["a.txt"]);
}

#[gpui_kit::test]
fn upload_all_sends_what_a_filter_hides_and_delete_takes_what_is_shown(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["new.txt", "other.css"], cx);

    filter(&mut app, "txt");
    app.click("upload-all");
    app.wait();

    assert!(world.server().node("/srv/new.txt").is_some());
    assert!(world.server().node("/srv/other.css").is_some());

    app.click(("local-files", 0_usize));
    app.press("ctrl-a");
    app.press("delete");
    app.click("dialog-confirm");

    let discarded = world.bin.0.lock().unwrap().clone();
    assert_eq!(discarded, [world.site().join("new.txt")]);
}

#[gpui_kit::test]
fn a_rename_out_of_the_filter_keeps_the_entry_in_sight_and_selected(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt", "b.txt"], cx);

    filter(&mut app, "a.");
    app.click(("local-files", 0_usize));
    app.press("f2");
    write(&mut app, "z");
    app.press("enter");
    app.wait();

    assert!(!app.has("local-filter"));
    assert_eq!(names(&mut app, "local-files"), ["b.txt", "z.txt"]);
    assert_eq!(chosen(&world, &mut app), ["z.txt"]);
}

#[gpui_kit::test]
fn a_new_folder_clears_the_filter(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt"], cx);

    filter(&mut app, "a");
    app.click(("local-files", 0_usize));
    app.press("ctrl-shift-n");

    assert!(!app.has("local-filter"));
    assert!(app.has("row-name"));
}

#[gpui_kit::test]
fn a_hit_of_the_search_that_is_filtered_out_clears_the_filter(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &["a.txt", "beta.css"], cx);

    filter(&mut app, "txt");
    app.press("ctrl-k");
    write(&mut app, "beta");
    app.press("enter");

    assert!(!app.has("local-filter"));
    assert_eq!(chosen(&world, &mut app), ["beta.css"]);
}

#[gpui_kit::test]
fn another_folder_starts_without_the_filter(cx: &mut TestAppContext) {
    let world = World::new();
    std::fs::create_dir_all(world.site().join("assets")).unwrap();
    let mut app = linked(&world, &["a.txt"], cx);

    filter(&mut app, "asset");
    app.double_click(("local-files", 0_usize));

    assert!(!app.has("local-filter"));
}

#[gpui_kit::test]
fn typing_goes_to_the_name_that_starts_so(cx: &mut TestAppContext) {
    let world = World::new();
    std::fs::create_dir_all(world.site().join("zoo")).unwrap();
    let names = ["alpha.txt", "beta.txt", "bravo.txt", "über.txt"];
    let mut app = linked(&world, &names, cx);
    on_this_pc(&mut app);
    app.click(("local-files", 1_usize));

    app.press("b");
    assert_eq!(chosen(&world, &mut app), ["beta.txt"]);
    app.press("b");
    assert_eq!(chosen(&world, &mut app), ["bravo.txt"]);

    app.cx.executor().advance_clock(Duration::from_secs(2));
    app.press("ü");
    assert_eq!(chosen(&world, &mut app), ["über.txt"]);

    app.cx.executor().advance_clock(Duration::from_secs(2));
    app.press("z");
    app.press("enter");
    assert!(
        !app.has(("local-files", 0_usize)),
        "the empty folder is open"
    );
}

#[gpui_kit::test]
fn paths_and_the_scp_command_go_to_the_clipboard(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = linked(&world, &[], cx);

    app.right_click(("remote-files", 1_usize));
    app.choose("Pfad kopieren");
    assert_eq!(clipboard(&app), "/srv/index.html");
    assert!(app.has("said"));

    app.right_click(("remote-files", 1_usize));
    app.choose_advanced("scp-Befehl kopieren");
    let command = "scp -s -- 'deploy@web.test:/srv/index.html' .";
    assert_eq!(clipboard(&app), command);

    app.click_with(("remote-files", 0_usize), Modifiers::control());
    app.right_click(("remote-files", 0_usize));
    app.choose("Pfade kopieren");
    assert_eq!(clipboard(&app), "/srv/assets\n/srv/index.html");

    app.cx.executor().advance_clock(Duration::from_secs(6));
    app.settle();
    assert!(!app.has("said"), "the word leaves again");
}

#[gpui_kit::test]
fn a_name_with_a_line_break_is_not_copied(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().add_file("/srv/0\nrm -rf ~");
    let mut app = linked(&world, &[], cx);
    app.cx.update(|_, cx| {
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("before".into()));
    });

    app.right_click(("remote-files", 1_usize));
    app.choose("Pfad kopieren");

    assert_eq!(clipboard(&app), "before");
    assert!(app.has("said"), "it says why");
}

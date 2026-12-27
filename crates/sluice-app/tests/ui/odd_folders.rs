//! Folders that are large or odd: names a server makes up, deep trees.

use gpui_kit::{TestAppContext, test::TestWindowExt as _};

use crate::common::{App, FINGERPRINT, World};

const WEB: (&str, usize) = ("server", 0);

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(FINGERPRINT);
    let mut app = world.start(cx);
    app.click(WEB);
    app.wait();
    app
}

/// What the rows of the server say, as many as are there.
fn rows(app: &mut App<'_>) -> Vec<String> {
    let found = (0_usize..).map_while(|row| {
        app.cx.update(|window, _| {
            let row = window.try_find(("remote-files", row))?;
            Some(row.label().unwrap_or_default().to_owned())
        })
    });
    found.collect()
}

#[gpui_kit::test]
fn odd_names_of_a_server_are_listed_harmlessly_and_the_rest_still_arrives(cx: &mut TestAppContext) {
    let world = World::new();
    let long = format!("{}.txt", "a".repeat(251));
    for name in [&long, "two\nlines.txt", "gpj.\u{202e}exe", "Notes", "notes"] {
        world.server().add_file(&format!("/srv/{name}"));
    }
    let mut app = connected(&world, cx);

    let said = rows(&mut app);
    assert!(said.iter().any(|row| row.starts_with(&long)));
    let hidden = |sign: char| sign.is_control() || sign == '\u{202e}';
    assert!(!said.iter().any(|row| row.chars().any(hidden)), "{said:?}");

    app.click(("remote-files", 0_usize));
    app.press("ctrl-a");
    app.click("download");
    app.wait();

    assert!(world.site().join(&long).is_file(), "255 letters fit");
    assert!(!world.site().join("two\nlines.txt").exists());
    let twins = ["Notes", "notes"].map(|name| world.site().join(name).is_file());
    assert_eq!(
        twins,
        [true, true],
        "Windows sees one file under both names"
    );
    let both = std::fs::read_dir(world.site()).unwrap().filter(|entry| {
        let name = entry.as_ref().unwrap().file_name();
        name.to_string_lossy().eq_ignore_ascii_case("notes")
    });
    assert_eq!(both.count(), 1, "one of them is left out");
}

#[gpui_kit::test]
fn thirty_levels_are_uploaded(cx: &mut TestAppContext) {
    let world = World::new();
    let deep = ["level"; 30].join("/");
    std::fs::create_dir_all(world.site().join(&deep)).unwrap();
    std::fs::write(world.site().join(&deep).join("bottom.txt"), "x").unwrap();
    let mut app = connected(&world, cx);

    app.click("upload-all");
    app.wait();

    let arrived = format!("/srv/{deep}/bottom.txt");
    assert_eq!(world.server().size(&arrived), Some(1));
}

//! Changing the rights of what is picked on the server.

use std::sync::atomic::Ordering;

use crate::common::{self, App, World};
use gpui_kit::{Modifiers, TestAppContext, test::TestWindowExt as _};

const ENTRY: &str = "Zugriffsrechte …";

/// Connected to `/srv` with the folder `assets`, then `about.txt` and `index.html`.
fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    if world.server().node("/srv/about.txt").is_none() {
        world.server().add_file("/srv/about.txt");
    }
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn ask(app: &mut App, row: usize) {
    app.right_click(("remote-files", row));
    app.choose_advanced(ENTRY);
}

fn label(app: &mut App, id: &'static str) -> String {
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn what_differs_stays_until_it_is_ticked(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().add_file("/srv/about.txt");
    world.server().set_mode("/srv/about.txt", 0o600);
    let mut app = connected(&world, cx);
    app.click(("remote-files", 1_usize));
    app.click_with(("remote-files", 2_usize), Modifiers::control());
    ask(&mut app, 2);
    assert_eq!(
        label(&mut app, "dialog-title"),
        "Zugriffsrechte von 2 Einträgen"
    );
    assert!(!app.offers("rights-change"), "nothing is ticked yet");

    // The group may write.
    app.click(("right", 4_usize));
    app.click("rights-change");
    app.wait();

    assert_eq!(world.server().mode("/srv/about.txt"), 0o620);
    assert_eq!(world.server().mode("/srv/index.html"), 0o664);
    assert_eq!(label(&mut app, "said"), "Rechte von 2 Einträgen geändert.");
}

#[gpui_kit::test]
fn a_typed_number_sets_every_right_and_a_wrong_one_cannot_be_used(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    ask(&mut app, 2);

    app.retype("rights-number", "79");
    assert!(!app.offers("rights-change"));
    app.retype("rights-number", "640");
    app.press("enter");
    app.wait();

    assert_eq!(world.server().mode("/srv/index.html"), 0o640);
    assert!(!app.has("dialog-title"));
}

#[gpui_kit::test]
fn content_is_changed_only_after_its_tick_and_links_are_left_out(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().add_link("/srv/assets/shortcut");
    let mut app = connected(&world, cx);
    ask(&mut app, 0);
    assert!(!app.has("rights-folders"));

    app.click("rights-inside");
    app.retype("rights-files", "600");
    app.click("rights-change");
    app.wait();

    assert_eq!(world.server().mode("/srv/assets/logo.svg"), 0o600);
    assert_eq!(world.server().mode("/srv/assets/shortcut"), 0o644);
    assert_eq!(
        label(&mut app, "said"),
        "Rechte von 2 Einträgen geändert, 1 Verknüpfung ausgelassen."
    );
}

#[gpui_kit::test]
fn what_could_not_be_changed_is_listed(cx: &mut TestAppContext) {
    let world = World::new();
    world
        .server()
        .refused
        .lock()
        .unwrap()
        .insert("index.html".into());
    let mut app = connected(&world, cx);
    app.click(("remote-files", 1_usize));
    app.click_with(("remote-files", 2_usize), Modifiers::control());
    ask(&mut app, 2);

    app.click(("right", 4_usize));
    app.click("rights-change");
    app.wait();

    assert_eq!(
        label(&mut app, "dialog-title"),
        "Nicht alle Rechte wurden geändert"
    );
    assert_eq!(world.server().mode("/srv/about.txt"), 0o664);
    app.press("escape");
    assert!(!app.has("dialog-title"));
}

#[gpui_kit::test]
fn a_server_without_the_command_is_said_so(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().no_chmod.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);
    ask(&mut app, 2);

    app.click(("right", 4_usize));
    app.click("rights-change");
    app.wait();

    assert_eq!(
        label(&mut app, "dialog-title"),
        "Dieser Server kann keine Rechte ändern"
    );
    app.click("dialog-confirm");
    assert!(!app.has("dialog-title"));
}

#[gpui_kit::test]
fn escape_closes_without_changing_and_links_have_no_rights(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().add_link("/srv/shortcut");
    let mut app = connected(&world, cx);
    ask(&mut app, 2);
    app.click(("right", 4_usize));
    app.press("escape");
    assert!(!app.has("dialog-title"));
    assert_eq!(world.server().mode("/srv/index.html"), 0o644);

    ask(&mut app, 3);
    assert!(!app.has("dialog-title"), "the entry is off for a link");
}

#[gpui_kit::test]
fn the_search_offers_it_for_what_is_picked_on_the_server(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = connected(&world, cx);
    app.click(("remote-files", 2_usize));

    app.press("ctrl-k");
    app.cx
        .update(|window, cx| window.input("zugriffsrechte", cx));
    app.settle();
    app.press("enter");

    assert_eq!(
        label(&mut app, "dialog-title"),
        "Zugriffsrechte von index.html"
    );
}

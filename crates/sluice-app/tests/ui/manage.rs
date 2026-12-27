//! The server management: when it opens, what it keeps and what it asks.

use crate::common::{self, App, World};
use gpui_kit::TestAppContext;

/// Two servers, with the management open on the first.
fn managing<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_two_servers();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app
}

#[gpui_kit::test]
fn without_a_server_the_form_opens_by_itself(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    assert!(app.has("submit"));
    app.listen();
    assert!(
        app.heard()
            .says_part("übernimm unten deine Server aus FileZilla")
    );

    app.click("close-manager");
    assert!(!app.has("submit"));
    assert!(app.has("welcome-logo"));

    app.click("welcome-new");
    assert!(app.has("submit"));
}

#[gpui_kit::test]
fn saving_is_only_offered_for_changes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = managing(&world, cx);
    assert!(!app.has("save"));

    app.fill("name", " (neu)");
    assert!(app.has("save"));

    app.click("save");
    assert!(!app.has("save"));
    assert!(world.saved("servers.json").contains("(neu)"));
}

#[gpui_kit::test]
fn switching_servers_does_not_drop_changes_unasked(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = managing(&world, cx);
    app.fill("name", " (neu)");

    app.click(("manage-server", 1_usize));
    app.click("dialog-cancel");
    assert!(app.has("save"), "still on the changed server");

    app.click(("manage-server", 1_usize));
    app.click("dialog-discard");
    assert!(!app.has("save"), "the other server, unchanged");
    assert!(!world.saved("servers.json").contains("(neu)"));
}

#[gpui_kit::test]
fn closing_can_save_the_changes_first(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = managing(&world, cx);
    app.fill("name", " (neu)");

    app.press("escape");
    assert!(app.has("dialog-discard"), "asked before closing");
    app.click("dialog-confirm");

    assert!(!app.has("submit"));
    assert!(world.saved("servers.json").contains("(neu)"));
}

#[gpui_kit::test]
fn an_incomplete_form_stays_when_it_should_be_saved(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.fill("host", "web.test");

    app.click("close-manager");
    app.click("dialog-confirm");

    assert!(app.has("submit"), "the form says what is missing");
    assert_eq!(world.saved("servers.json"), "");
}

#[gpui_kit::test]
fn connecting_saves_the_changes_first(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_known_key(common::FINGERPRINT);
    let mut app = managing(&world, cx);
    app.fill("name", " (neu)");

    app.click("submit");

    assert!(world.saved("servers.json").contains("(neu)"));
    assert!(app.has(("remote-files", 0_usize)));
}

#[gpui_kit::test]
fn tab_does_not_leave_the_dialog(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = managing(&world, cx);

    // More steps than the dialog has stops, so that it has to start over.
    let mut came_round = 0;
    for _ in 0..100 {
        app.press("tab");
        assert!(!app.has_keyboard("menu-file"), "behind the dialog");
        assert!(!app.has_keyboard("nav-servers"), "behind the dialog");
        came_round += usize::from(app.has_keyboard("submit"));
    }

    assert!(came_round > 1, "Tab goes round inside");
}

#[gpui_kit::test]
fn removing_the_connected_server_disconnects(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    let mut app = world.start(cx);
    app.click(("server", 0_usize));

    app.click("nav-servers");
    app.click("remove");
    app.click("dialog-confirm");
    app.click("close-manager");

    assert!(app.has("welcome-new"));
    assert!(!app.has(("remote-files", 0_usize)));
}

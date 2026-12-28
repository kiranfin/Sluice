//! Servers in groups: the headings of the lists and the group field of the form.

use crate::common::{App, World};
use gpui_kit::TestAppContext;

/// `pi` without a group, `web` of `Kunde` and `db` of `Verein`.
fn seed_groups(world: &World) {
    world.seed_two_accounts();
    world.seed(
        "servers.json",
        r#"[{"id":"one","name":"web","group":"Kunde","host":"web.test","port":22,"user":"deploy"},
        {"id":"two","name":"db","group":"Verein","host":"db.test","port":22,"user":"admin"},
        {"id":"three","name":"pi","host":"pi.test","port":22,"user":"pi"}]"#,
    );
}

fn saved_group(world: &World, server: usize) -> serde_json::Value {
    let servers: serde_json::Value = serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[server]["group"].clone()
}

/// Which of the three servers the sidebar shows.
fn listed(app: &mut App<'_>) -> [bool; 3] {
    [0_usize, 1, 2].map(|index| app.has(("nav-server", index)))
}

#[gpui_kit::test]
fn a_heading_folds_its_group_and_stays_folded(cx: &mut TestAppContext) {
    let world = World::new();
    seed_groups(&world);
    let mut app = world.start(cx);
    assert!(
        !app.has(("nav-group", 0_usize)),
        "no heading for the ungrouped"
    );
    assert_eq!(listed(&mut app), [true; 3]);

    app.click(("nav-group", 1_usize));

    assert_eq!(listed(&mut app), [false, true, true]);
    let folded = App::saved_setting(&world, "/layout/folded_groups");
    assert_eq!(folded, serde_json::json!(["Kunde"]));

    app.click("nav-servers");
    app.click(("manage-group", 2_usize));
    assert!(
        !app.has(("manage-server", 1_usize)),
        "also folded in the dialog"
    );
    app.press("escape");
    app.click(("nav-group", 1_usize));
    assert_eq!(listed(&mut app), [true, false, true]);
}

#[gpui_kit::test]
fn a_connected_server_stays_in_sight_in_a_folded_group(cx: &mut TestAppContext) {
    let world = World::new();
    seed_groups(&world);
    let mut app = world.start(cx);

    app.click(("nav-server", 0_usize));
    app.click(("nav-group", 1_usize));
    app.click(("nav-group", 2_usize));

    assert_eq!(listed(&mut app), [true, false, true]);
}

#[gpui_kit::test]
fn the_narrow_rail_shows_every_server(cx: &mut TestAppContext) {
    let world = World::new();
    seed_groups(&world);
    let mut app = world.start(cx);
    app.click(("nav-group", 1_usize));

    app.click("fold-sidebar");

    assert!(!app.has(("nav-group", 1_usize)));
    assert_eq!(listed(&mut app), [true; 3]);
}

#[gpui_kit::test]
fn a_typed_group_is_saved_and_gets_a_heading(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);
    app.click("nav-servers");
    assert!(!app.has("choose-group"), "no group is known yet");

    app.fill("group", " Verein ");
    app.click("save");

    assert_eq!(saved_group(&world, 0), "Verein");
    assert!(app.has(("nav-group", 0_usize)));
    assert!(app.has("choose-group"));
}

#[gpui_kit::test]
fn a_known_group_can_be_picked_and_left_again(cx: &mut TestAppContext) {
    let world = World::new();
    seed_groups(&world);
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.click(("manage-server", 2_usize));

    app.click("choose-group");
    app.choose("Verein");
    app.click("save");
    assert_eq!(saved_group(&world, 2), "Verein");

    app.click("choose-group");
    app.choose("Keine Gruppe");
    app.click("save");
    assert_eq!(saved_group(&world, 2), serde_json::Value::Null);
}

#[gpui_kit::test]
fn escape_closes_the_list_of_groups_before_the_dialog(cx: &mut TestAppContext) {
    let world = World::new();
    seed_groups(&world);
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.click("choose-group");

    app.press("escape");
    assert!(app.has("submit"), "the management stays");

    app.press("escape");
    assert!(!app.has("submit"), "and has the keyboard back");
}

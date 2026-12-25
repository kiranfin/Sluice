//! Making a new server from a saved one.

use crate::common::{App, PASSWORD, World};
use gpui_kit::TestAppContext;

fn saved_servers(world: &World) -> Vec<serde_json::Value> {
    serde_json::from_str(&world.saved("servers.json")).unwrap()
}

/// The password saved for the server at `index`.
fn password(world: &World, index: usize) -> Option<String> {
    let id = saved_servers(world)[index]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    world.secrets.0.lock().unwrap().get(&id).cloned()
}

/// The dialog with a duplicate of the only server in the form.
fn duplicate(world: &World, app: &mut App<'_>) {
    app.right_click(("nav-server", 0_usize));
    app.choose("Duplizieren");
    assert_eq!(saved_servers(world).len(), 1, "nothing is saved yet");
}

#[gpui_kit::test]
fn a_saved_duplicate_has_its_own_id_and_the_password(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    duplicate(&world, &mut app);
    app.click("save");

    let servers = saved_servers(&world);
    assert_eq!(servers[1]["name"], "web (Kopie)");
    assert_eq!(servers[1]["host"], "web.test");
    assert_ne!(servers[1]["id"], servers[0]["id"]);
    assert_eq!(password(&world, 1).as_deref(), Some(PASSWORD));
    assert_eq!(password(&world, 0).as_deref(), Some(PASSWORD));
}

#[gpui_kit::test]
fn another_account_or_protocol_gets_no_password(cx: &mut TestAppContext) {
    for field in ["host", "user", "protocol"] {
        let world = World::new();
        world.seed_server();
        let mut app = world.start(cx);
        duplicate(&world, &mut app);

        if field == "protocol" {
            app.click("protocol");
            app.press("down");
            app.press("enter");
        } else {
            app.fill(field, "x");
        }
        app.click("save");

        assert_eq!(saved_servers(&world).len(), 2, "{field}");
        assert_eq!(password(&world, 1), None, "{field}");
    }
}

#[gpui_kit::test]
fn a_duplicate_takes_the_folders_and_the_group_along(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed(
        "servers.json",
        r#"[{"id":"one","name":"web","group":"Kunde","host":"web.test","port":22,"user":"deploy",
        "more_pairs":[{"name":"blog","local":"C:\\blog","remote":"/srv/blog"}],
        "bookmarks":[{"remote":"/var/log"}],"last_connected":1700000000}]"#,
    );
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.click("duplicate");
    app.click("save");

    let servers = saved_servers(&world);
    for kept in ["group", "more_pairs", "bookmarks"] {
        assert_eq!(servers[1][kept], servers[0][kept], "{kept}");
    }
    assert_eq!(servers[1]["last_connected"], serde_json::Value::Null);
}

#[gpui_kit::test]
fn leaving_an_unsaved_duplicate_asks(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);
    duplicate(&world, &mut app);

    app.click(("manage-server", 0_usize));
    app.click("dialog-discard");

    assert_eq!(saved_servers(&world).len(), 1);
}

#[gpui_kit::test]
fn duplicating_a_changed_server_asks_first(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);
    app.click("nav-servers");
    app.fill("name", "-neu");

    app.click("duplicate");
    app.click("dialog-confirm");
    app.click("save");

    let servers = saved_servers(&world);
    assert_eq!(servers[0]["name"], "web-neu");
    assert_eq!(servers[1]["name"], "web-neu (Kopie)");
}

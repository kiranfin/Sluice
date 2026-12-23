//! Managing saved servers.

use crate::common::{self, World};
use gpui_kit::TestAppContext;

const SITEMANAGER: &str = r#"<FileZilla3><Servers>
  <Server><Host>a.test</Host><Protocol>1</Protocol><User>a</User><Logontype>1</Logontype>
    <Pass encoding="base64">b25l</Pass><Name>A</Name></Server>
  <Server><Host>b.test</Host><Protocol>1</Protocol><User>b</User><Logontype>1</Logontype>
    <Pass encoding="base64">dHdv</Pass><Name>B</Name></Server>
</Servers></FileZilla3>"#;

#[gpui_kit::test]
fn only_the_ticked_servers_are_taken_from_filezilla(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("sitemanager.xml", SITEMANAGER);
    let mut app = world.start(cx);

    app.click("pick-import");
    app.click(("import", 1_usize));
    app.click("dialog-confirm");

    let saved = world.saved("servers.json");
    assert!(saved.contains("a.test") && !saved.contains("b.test"));
    assert_eq!(world.secrets.values(), ["one"]);
    assert_eq!(world.saved("sitemanager.xml"), SITEMANAGER);
    app.click("pick-import");
    assert!(
        app.has(("import", 0_usize)),
        "the other one is still offered"
    );
}

#[gpui_kit::test]
fn removing_a_server_also_forgets_its_password(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.click("remove");
    app.click("dialog-confirm");

    assert!(!app.has(("manage-server", 0_usize)));
    assert!(!app.has(("nav-server", 0_usize)));
    assert!(!world.saved("servers.json").contains("web.test"));
    assert_eq!(world.secrets.values(), [""; 0]);
}

#[gpui_kit::test]
fn editing_keeps_the_saved_password(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.fill("name", " (neu)");
    app.click("save");

    assert!(world.saved("servers.json").contains("(neu)"));
    assert_eq!(world.secrets.values(), [common::PASSWORD]);
}

#[gpui_kit::test]
fn the_icon_and_color_of_a_server_can_be_changed(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.click(("server-icon", 2_usize));
    app.click(("server-color", 5_usize));
    app.click("save");

    let saved = world.saved("servers.json");
    let servers: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(servers[0]["icon"], "cloud", "{saved}");
    assert_eq!(servers[0]["color"], 5, "{saved}");
    assert!(!app.has("save"), "nothing is left to save");
}

#[gpui_kit::test]
fn the_other_icons_fold_out_and_in_again_after_the_choice(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    assert!(!app.has(("server-icon", 9_usize)), "folded at first");
    app.click("server-icon-fold");
    app.click(("server-icon", 54_usize));

    assert!(
        !app.has(("server-icon", 9_usize)),
        "folded after the choice"
    );
    app.click("save");
    let saved = world.saved("servers.json");
    assert!(saved.contains(r#""icon": "leaf""#), "{saved}");
}

#[gpui_kit::test]
fn an_incomplete_form_saves_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("submit");

    assert_eq!(world.saved("servers.json"), "");
}

#[gpui_kit::test]
fn a_damaged_server_list_is_not_overwritten(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("servers.json", "{broken");
    let mut app = world.start(cx);

    app.fill("host", "web.test");
    app.fill("user", "deploy");
    app.click("submit");

    assert_eq!(world.saved("servers.json"), "{broken");
}

#[gpui_kit::test]
fn escape_closes_only_the_dialog_on_top(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    world.seed("sitemanager.xml", SITEMANAGER);
    let mut app = world.start(cx);
    app.click("nav-servers");

    app.click("pick-import");
    app.press("escape");
    assert!(!app.has("dialog-confirm"), "import dialog");
    assert!(app.has("submit"), "the management stays");

    app.click("remove");
    app.press("escape");
    assert!(!app.has("dialog-confirm"), "remove dialog");
    assert!(app.has("submit"));

    app.press("escape");
    assert!(!app.has("submit"), "now the management closes");
    assert!(world.saved("servers.json").contains("web.test"));
}

#[gpui_kit::test]
fn a_new_host_or_user_forgets_the_saved_password(cx: &mut TestAppContext) {
    for field in ["host", "user"] {
        let world = World::new();
        world.seed_server();
        let mut app = world.start(cx);

        app.click("nav-servers");
        app.fill(field, "x");
        app.click("save");

        assert_eq!(world.secrets.values(), [""; 0], "{field}");
    }
}

#[gpui_kit::test]
fn changing_to_plain_ftp_forgets_the_saved_password(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.click("protocol");
    app.press("down");
    app.press("down");
    app.press("enter");
    app.click("save");

    assert!(world.saved("servers.json").contains("\"ftp\""));
    assert_eq!(world.secrets.values(), [""; 0]);
}

#[gpui_kit::test]
fn a_password_typed_with_the_new_address_is_saved(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.fill("host", "x");
    app.fill("password", "another");
    app.click("save");

    assert_eq!(world.secrets.values(), ["another"]);
}

#[gpui_kit::test]
fn coming_to_the_front_shows_what_another_instance_saved(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_server();
    let mut app = world.start(cx);
    app.cx.deactivate_window();
    world.seed_two_servers();
    app.settle();
    assert_eq!(app.count("nav-server"), 1, "not read while in the back");

    app.cx.update(|window, _| window.activate_window());
    app.settle();

    assert_eq!(app.count("nav-server"), 2);
}

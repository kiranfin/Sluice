//! Taking servers over from `FileZilla` and from the SSH configuration.

use crate::common::{App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use serde_json::Value;

const SITEMANAGER: &str = r#"<FileZilla3><Servers>
  <Server><Host>a.test</Host><Protocol>1</Protocol><User>a</User><Logontype>1</Logontype>
    <Pass encoding="base64">b25l</Pass><Name>A</Name></Server>
  <Server><Host>b.test</Host><Protocol>1</Protocol><User>b</User><Logontype>1</Logontype>
    <Pass encoding="base64">dHdv</Pass><Name>B</Name></Server>
</Servers></FileZilla3>"#;

/// `door` and, behind it, `inside`.
const CONFIG: &str = "Host inside\n  ProxyJump door\nHost door\n  HostName door.test\n";

fn saved(world: &World) -> Vec<Value> {
    serde_json::from_str(&world.saved("servers.json")).unwrap_or_default()
}

fn named<'a>(servers: &'a [Value], name: &str) -> &'a Value {
    servers
        .iter()
        .find(|server| server["name"] == name)
        .unwrap()
}

fn label(app: &mut App, id: (&'static str, usize)) -> String {
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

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
fn a_ticked_server_brings_its_jump_host_from_the_ssh_configuration(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_ssh("config", CONFIG);
    let mut app = world.start(cx);

    app.click("pick-import");
    // Without `door` there is no way to `inside`, so both are cleared, and ticking `inside`
    // brings `door` back.
    app.click(("import", 0_usize));
    app.click(("import", 1_usize));
    app.click("dialog-confirm");

    let servers = saved(&world);
    assert_eq!(servers.len(), 2);
    assert_eq!(
        named(&servers, "inside")["jump"],
        named(&servers, "door")["id"]
    );
    assert_eq!(named(&servers, "door")["host"], "door.test");
    assert_eq!(named(&servers, "door")["user"], "kiran");
    assert_eq!(world.saved("home/.ssh/config"), CONFIG);
}

#[gpui_kit::test]
fn a_jump_host_sluice_already_has_is_used(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed(
        "servers.json",
        r#"[{"id":"saved","name":"Büro","host":"door.test","port":22,"user":"kiran"}]"#,
    );
    world.seed_ssh("config", CONFIG);
    let mut app = world.start(cx);

    app.click("nav-servers");
    app.click("pick-import");
    assert!(!app.has(("import", 1_usize)), "only `inside` is new");
    app.click("dialog-confirm");

    let servers = saved(&world);
    assert_eq!(named(&servers, "inside")["jump"], "saved");
}

#[gpui_kit::test]
fn a_source_that_cannot_be_read_does_not_hide_the_other(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("sitemanager.xml", "<FileZilla3><Server>");
    world.seed_ssh("config", CONFIG);
    let mut app = world.start(cx);

    app.click("pick-import");

    let warning = label(&mut app, ("source-failed", 0));
    assert!(warning.contains("FileZilla"), "{warning}");
    assert!(app.has(("import", 1_usize)));
}

#[gpui_kit::test]
fn an_entry_that_is_left_out_is_named_with_the_reason(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_ssh("config", "Host cloud\n  ProxyCommand aws ssm %h\n");
    let mut app = world.start(cx);

    app.click("pick-import");

    let shown = label(&mut app, ("left-out", 0));
    assert_eq!(shown, "cloud: braucht ProxyCommand");
    assert!(!app.has(("import", 0_usize)));
}

//! A typed password stays in memory: it is in no line of the log and in no file.

use std::{fs::File, sync::Mutex};

use gpui_kit::TestAppContext;
use tracing::Level;

use crate::common::{FINGERPRINT, PASSWORD, World, written};

/// A wrong password, which is as secret as the right one.
const WRONG: &str = "made-up-wrong-word-91b2";

#[gpui_kit::test]
fn a_typed_password_reaches_no_log_and_no_file(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(FINGERPRINT);
    world.secrets.0.lock().unwrap().clear();
    world.write_local("a.txt", "made up");
    // Everything the app says, in a file of the data folder like the real log.
    let log = File::create(world.folder.0.join("sluice.log")).unwrap();
    let heard = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_writer(Mutex::new(log))
        .finish();
    let _heard = tracing::subscriber::set_default(heard);
    let mut app = world.start(cx);

    app.click(("server", 0_usize));
    app.fill("secret", WRONG);
    app.press("enter");
    app.fill("secret", PASSWORD);
    app.press("enter");
    app.click("upload-all");
    app.wait();

    assert_eq!(world.server().size("/srv/a.txt"), Some(7));
    assert!(!written(&world.folder.0, PASSWORD));
    assert!(!written(&world.folder.0, WRONG));
}

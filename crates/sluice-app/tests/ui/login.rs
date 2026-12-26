//! A server that asks for more than the password: a one-time code.

use std::{fs, path::Path, sync::atomic::Ordering};

use crate::common::{self, App, PASSWORD, World};
use gpui_kit::TestAppContext;

/// Nothing else in the data folder could hold this by chance.
const CODE: &str = "made-up-code-4711";
const ROW: (&str, usize) = ("remote-files", 0);

/// One saved server that asks for a code after the password.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    *world.connector.code.lock().unwrap() = Some(CODE);
    world
}

fn connecting<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app
}

fn answer(app: &mut App, code: &str) {
    app.fill("answer-0", code);
    app.press("enter");
}

/// Whether any file below `folder` contains `text`.
fn written(folder: &Path, text: &str) -> bool {
    fs::read_dir(folder).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() {
            return written(&path, text);
        }
        String::from_utf8_lossy(&fs::read(path).unwrap()).contains(text)
    })
}

#[gpui_kit::test]
fn a_code_is_asked_once_for_files_transfers_and_terminal(cx: &mut TestAppContext) {
    let world = world();
    for name in ["a.txt", "b.txt", "c.txt"] {
        world.write_local(name, "made up");
    }
    let mut app = connecting(&world, cx);
    assert!(!app.has(ROW), "nothing before the code");

    answer(&mut app, CODE);
    app.click("upload-all");
    app.wait();
    app.press("ctrl-ö");

    assert_eq!(world.server().copies.load(Ordering::Relaxed), 3);
    assert!(app.has("terminal-grid"));
    assert_eq!(*world.connector.asked.lock().unwrap(), 1);
    assert_eq!(*world.connector.logins.lock().unwrap(), 1);
    assert!(!written(&world.folder.0, CODE), "the code is in a file");
    assert_eq!(world.secrets.values(), [PASSWORD]);
}

#[gpui_kit::test]
fn escape_and_cancel_end_the_login(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connecting(&world, cx);

    assert!(app.has("dialog-confirm"));
    app.press("escape");
    assert!(!app.has("dialog-confirm"));

    app.click("connect-again");
    app.click("dialog-cancel");
    assert!(!app.has("dialog-confirm"));
    assert!(app.has("connect-again"));
    assert!(!app.has(ROW));
}

#[gpui_kit::test]
fn a_wrong_code_offers_another_try_without_asking_for_the_password(cx: &mut TestAppContext) {
    let world = world();
    world.secrets.0.lock().unwrap().clear();
    let mut app = connecting(&world, cx);
    app.fill("secret", PASSWORD);
    app.press("enter");

    answer(&mut app, "wrong");

    assert!(app.has("login-again") && app.has("other-password"));
    assert!(world.secrets.values().is_empty(), "nothing worked yet");

    // Straight to the code: the password that was typed is still there.
    app.click("login-again");
    answer(&mut app, CODE);

    assert!(app.has(ROW));
    assert_eq!(world.secrets.values(), [PASSWORD]);
}

#[gpui_kit::test]
fn another_password_can_be_typed_after_a_refusal(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connecting(&world, cx);
    answer(&mut app, "wrong");

    app.click("other-password");
    app.fill("secret", PASSWORD);
    app.press("enter");
    answer(&mut app, CODE);

    assert!(app.has(ROW));
    assert_eq!(*world.connector.asked.lock().unwrap(), 2);
}

#[gpui_kit::test]
fn a_server_that_hangs_up_is_reported(cx: &mut TestAppContext) {
    let world = world();
    world.connector.hangs_up.store(true, Ordering::Relaxed);
    let mut app = connecting(&world, cx);
    assert!(app.has("dialog-confirm"), "the code is asked for");
    assert!(!app.has("login-again"));

    world.server().release();
    app.settle();
    assert!(app.has("login-again"), "the server did not wait");
    assert!(app.has("dialog-confirm"), "and a dialog says so");

    app.click("dialog-cancel");
    assert!(!app.has("dialog-confirm"));
    assert!(app.has("login-again"));
    assert!(!app.has("other-password"), "no password was refused");

    world.connector.hangs_up.store(false, Ordering::Relaxed);
    app.click("login-again");
    answer(&mut app, CODE);
    assert!(app.has(ROW));
}

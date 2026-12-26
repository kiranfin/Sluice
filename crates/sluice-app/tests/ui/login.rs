//! A server that asks for more than the password: a one-time code.

use std::{fs, path::Path, sync::atomic::Ordering, time::Duration};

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

/// Two uploads under way when the login that was asked for goes.
fn lose_while_uploading<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.write_local("a.txt", "made up");
    world.write_local("b.txt", "made up");
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = connecting(world, cx);
    // A test window does not come up in front by itself.
    app.cx.update(|window, _| window.activate_window());
    answer(&mut app, CODE);
    app.click("upload-all");
    app.wait();
    lose(world, &mut app);
    app
}

fn lose(world: &World, app: &mut App) {
    world.server().drop_logins();
    world.server().release();
    app.wait();
}

fn waiting(app: &mut App) -> String {
    app.cx.update(|window, _| {
        let status = gpui_kit::test::TestWindowExt::find(window, "login-status");
        status.label().unwrap_or_default().to_owned()
    })
}

fn copies(world: &World) -> usize {
    world.server().copies.load(Ordering::Relaxed)
}

#[gpui_kit::test]
fn transfers_wait_for_a_new_login_and_go_on_after_it(cx: &mut TestAppContext) {
    let world = world();
    let mut app = lose_while_uploading(&world, cx);
    assert_eq!(waiting(&mut app), "2 Übertragungen warten auf Anmeldung");
    assert!(app.has(("log-in-transfer", 1_usize)));
    assert!(!app.has("transfer-status"), "nothing is under way");
    assert_eq!(copies(&world), 0);
    assert_eq!(*world.connector.asked.lock().unwrap(), 1, "not by itself");

    app.click("status-log-in");
    answer(&mut app, CODE);
    app.wait();

    assert_eq!(copies(&world), 2);
    assert!(!app.has("login-status"));
    assert_eq!(*world.connector.asked.lock().unwrap(), 2);
}

#[gpui_kit::test]
fn a_login_that_was_cancelled_can_be_asked_for_again(cx: &mut TestAppContext) {
    let world = world();
    let mut app = lose_while_uploading(&world, cx);

    app.click(("log-in-transfer", 1_usize));
    app.click("dialog-cancel");
    assert_eq!(waiting(&mut app), "2 Übertragungen warten auf Anmeldung");

    app.click(("log-in-transfer", 2_usize));
    answer(&mut app, CODE);
    app.wait();
    assert_eq!(copies(&world), 2);
}

#[gpui_kit::test]
fn a_login_in_another_tab_is_handed_over(cx: &mut TestAppContext) {
    let world = world();
    let mut app = lose_while_uploading(&world, cx);

    app.right_click(("tab", 0_usize));
    app.choose("Tab duplizieren");
    answer(&mut app, CODE);
    app.wait();

    assert_eq!(app.count("tab"), 2);
    assert_eq!(copies(&world), 2);
    assert!(!app.has("login-status"));
}

#[gpui_kit::test]
fn waiting_transfers_fail_if_the_account_was_changed(cx: &mut TestAppContext) {
    let world = world();
    let mut app = lose_while_uploading(&world, cx);
    app.click("nav-servers");
    app.fill("user", "x");
    app.click("save");
    app.click("close-manager");

    // Another account has no saved password.
    app.click("status-log-in");
    app.fill("secret", PASSWORD);
    app.press("enter");
    answer(&mut app, CODE);
    app.wait();

    assert!(!app.has("login-status"));
    assert!(app.has(("retry-transfer", 1_usize)));
    assert_eq!(copies(&world), 0);
}

#[gpui_kit::test]
fn waiting_transfers_of_a_removed_server_are_given_up(cx: &mut TestAppContext) {
    let world = world();
    let mut app = lose_while_uploading(&world, cx);
    app.click("nav-servers");
    app.click("remove");
    app.click("dialog-confirm");
    app.click("close-manager");

    app.click("status-log-in");
    app.wait();

    assert!(!app.has("login-status"));
    assert!(app.has(("retry-transfer", 1_usize)));
}

#[gpui_kit::test]
fn windows_tells_once_when_only_waiting_transfers_are_left(cx: &mut TestAppContext) {
    let world = world();
    world.write_local("a.txt", "made up");
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = connecting(&world, cx);
    app.cx.update(|window, _| window.activate_window());
    answer(&mut app, CODE);
    app.click("upload-all");
    app.cx.deactivate_window();
    app.cx.executor().advance_clock(Duration::from_secs(15));
    lose(&world, &mut app);
    app.wait();

    let shown = app.cx.shown_system_notifications();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title.to_string(), "Sluice wartet auf dich");
    let body = shown[0].body.to_string();
    assert!(body.ends_with("wartet auf Anmeldung."), "{body}");
}

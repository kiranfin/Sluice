//! Opening, saving and following with `sudo`: when its password is asked for, what it does
//! without one and that it is kept nowhere.

use std::{fs, path::Path, sync::atomic::Ordering};

use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_remote::{Finish, NoRoot};

use crate::common::{self, App, World};
use crate::editor::{connected, edit, retype_all};

/// Rows of the server column: the folder first, then the files by name.
const SECRET: usize = 1;
const NGINX: usize = 3;

const HIDDEN: &str = "/srv/geheim.conf";
const CONF: &str = "/srv/nginx.conf";
const WORD: &str = "hunter2-for-sudo";

/// Two files only root may read and write.
fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    for path in [HIDDEN, CONF] {
        world.server().write(path, b"old");
        world.server().sudo.lock(path, WORD);
    }
    world
}

fn label(app: &mut App, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

/// Whether the window for the password is on screen.
fn asks(app: &mut App) -> bool {
    app.has("dialog-title") && label(app, "dialog-title") == "Passwort für sudo"
}

fn give(app: &mut App, password: &str) {
    app.fill("sudo-secret", password);
    app.click("dialog-confirm");
}

/// Whether any file below `folder` holds the password.
fn written_down(folder: &Path) -> bool {
    let entries = fs::read_dir(folder).unwrap();
    entries.map(Result::unwrap).any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            return written_down(&path);
        }
        let bytes = fs::read(path).unwrap_or_default();
        bytes
            .windows(WORD.len())
            .any(|part| part == WORD.as_bytes())
    })
}

#[gpui_kit::test]
fn opening_and_saving_with_sudo_ask_once(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);

    edit(&mut app, SECRET);
    app.click("editor-open-root");
    assert_eq!(label(&mut app, "dialog-title"), "Passwort für sudo");
    assert!(!app.has("sudo-wrong"));
    give(&mut app, "wrong");
    assert!(app.has("sudo-wrong"), "asked anew");
    give(&mut app, WORD);

    assert!(app.has("editor-root"));
    assert!(app.has("status-root"));
    retype_all(&mut app, "new");
    app.press("ctrl-s");
    assert_eq!(world.server().content(HIDDEN), b"new");
    app.press("ctrl-w");

    edit(&mut app, NGINX);
    app.click("editor-open-root");
    assert!(!asks(&mut app), "not a second time");
    assert!(app.has("editor-save"));
    assert!(!written_down(&world.folder.0));
}

#[gpui_kit::test]
fn disconnecting_forgets_the_password(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    edit(&mut app, SECRET);
    app.click("editor-open-root");
    give(&mut app, WORD);
    app.press("ctrl-w");

    app.click("menu-server");
    app.choose("Verbindung trennen");
    assert!(!app.has("status-root"));
    app.click("connect-again");
    edit(&mut app, SECRET);
    app.click("editor-open-root");

    assert!(asks(&mut app), "asked anew");
}

#[gpui_kit::test]
fn a_file_changed_on_the_server_is_a_conflict_with_sudo_too(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    edit(&mut app, SECRET);
    app.click("editor-open-root");
    give(&mut app, WORD);
    world.server().touch_later(HIDDEN);

    retype_all(&mut app, "mine");
    app.press("ctrl-s");

    assert!(app.has("dialog-overwrite"));
    assert_eq!(world.server().size(HIDDEN), Some(100));
    app.click("dialog-overwrite");
    assert_eq!(world.server().content(HIDDEN), b"mine");
}

#[gpui_kit::test]
fn a_refused_save_offers_sudo_and_a_sudo_without_password_asks_for_none(cx: &mut TestAppContext) {
    let world = world();
    let sudo = &world.server().sudo;
    sudo.unreadable.lock().unwrap().clear();
    *sudo.password.lock().unwrap() = None;
    let mut app = connected(&world, cx);
    edit(&mut app, NGINX);

    retype_all(&mut app, "mine");
    app.press("ctrl-s");
    assert_eq!(world.server().content(CONF), b"old");
    app.click("editor-save-root");

    assert!(!asks(&mut app));
    assert_eq!(world.server().content(CONF), b"mine");
    assert!(app.has("editor-root"));
}

#[gpui_kit::test]
fn without_a_password_nothing_is_opened(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    edit(&mut app, SECRET);
    app.click("editor-open-root");

    app.click("dialog-cancel");

    assert!(app.has("editor-open-root"), "still offered");
    assert!(!asks(&mut app));
    assert!(!app.has("status-root"));
}

#[gpui_kit::test]
fn another_program_gets_a_hidden_file_only_after_a_yes(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    let mut app = connected(&world, cx);

    edit(&mut app, SECRET);
    assert_eq!(
        label(&mut app, "dialog-title"),
        "geheim.conf mit sudo öffnen?"
    );
    app.click("dialog-confirm");
    give(&mut app, WORD);
    let opened = world.editor.0.lock().unwrap().pop().unwrap().0;
    assert_eq!(fs::read(&opened).unwrap(), b"old");

    fs::write(&opened, b"mine").unwrap();
    app.wait();
    app.wait();
    assert_eq!(world.server().content(HIDDEN), b"mine");
}

#[gpui_kit::test]
fn an_account_without_sudo_is_told_so(cx: &mut TestAppContext) {
    let world = world();
    *world.server().sudo.refuses.lock().unwrap() = Some(NoRoot::NotAllowed);
    let mut app = connected(&world, cx);
    edit(&mut app, SECRET);

    app.click("editor-open-root");

    assert_eq!(label(&mut app, "dialog-title"), "Mit sudo geht es nicht");
    assert!(!app.has("dialog-confirm"), "nothing to try in a terminal");
    app.click("dialog-cancel");
    assert!(app.has("editor-open-root"));
}

#[gpui_kit::test]
fn a_sudo_that_wants_a_terminal_leads_there(cx: &mut TestAppContext) {
    let world = world();
    *world.server().sudo.refuses.lock().unwrap() = Some(NoRoot::NeedsTerminal);
    let mut app = connected(&world, cx);
    edit(&mut app, SECRET);
    app.click("editor-open-root");

    app.click("dialog-confirm");

    assert!(
        !app.has("editor-denied"),
        "the empty editor is out of the way"
    );
    assert_eq!(world.server().shells.count(), 1);
}

#[gpui_kit::test]
fn writing_directly_offers_sudo_as_a_second_way(cx: &mut TestAppContext) {
    let world = world();
    let sudo = &world.server().sudo;
    sudo.unreadable.lock().unwrap().clear();
    sudo.unwritable.lock().unwrap().clear();
    *sudo.password.lock().unwrap() = None;
    world.server().direct_only.store(true, Ordering::Relaxed);
    let mut app = connected(&world, cx);
    edit(&mut app, NGINX);
    retype_all(&mut app, "mine");
    app.press("ctrl-s");

    app.click("dialog-root");

    assert_eq!(world.server().content(CONF), b"mine");
}

#[gpui_kit::test]
fn a_hidden_log_is_followed_with_sudo(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let follows = &world.server().follows;
    app.click(("remote-files", SECRET));
    app.right_click(("remote-files", SECRET));
    app.choose_advanced("Log ansehen");
    app.wait();
    follows.say(0, "sluice-denied\n");
    follows.end(0, Finish::Code(0));
    app.wait();

    app.click("log-root");
    give(&mut app, WORD);
    app.wait();

    assert_eq!(follows.count(), 2);
    assert_eq!(label(&mut app, "log-state"), "Läuft mit sudo");
    assert!(app.has("status-root"));
}

#[gpui_kit::test]
fn a_save_that_is_not_to_go_with_sudo_stays_unsent_and_says_why(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    let sudo = &world.server().sudo;
    sudo.unreadable.lock().unwrap().clear();
    let mut app = connected(&world, cx);
    edit(&mut app, NGINX);
    let opened = world.editor.0.lock().unwrap().pop().unwrap().0;

    fs::write(&opened, b"mine").unwrap();
    app.wait();
    app.wait();
    assert_eq!(
        label(&mut app, "dialog-title"),
        "nginx.conf mit sudo speichern?"
    );
    app.click("dialog-cancel");

    assert!(app.has("edit-retry"));
    assert_eq!(world.server().content(CONF), b"old");
}

#[gpui_kit::test]
fn a_server_without_a_shell_is_offered_no_sudo(cx: &mut TestAppContext) {
    let world = world();
    let mut servers: serde_json::Value =
        serde_json::from_str(&world.saved("servers.json")).unwrap();
    servers[0]["protocol"] = "ftp".into();
    servers[0]["port"] = 21.into();
    world.seed("servers.json", &servers.to_string());
    let mut app = connected(&world, cx);

    edit(&mut app, SECRET);

    assert!(app.has("editor-unloaded"), "as for any other failure");
    assert!(!app.has("editor-open-root"));
}

#[gpui_kit::test]
fn changes_left_from_a_sudo_edit_go_up_with_sudo_again(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"edit_with":"External"}"#);
    // An earlier run opened the file with `sudo` and ended before the save went up.
    let folder = world.folder.0.join("edits").join("left");
    fs::create_dir_all(folder.join("file")).unwrap();
    fs::write(folder.join("file").join("geheim.conf"), "from before").unwrap();
    let modified = world.server().node(HIDDEN).unwrap().modified;
    let record = format!(
        r#"{{"server":"one","server_name":"web","remote":"{HIDDEN}","copy":"geheim.conf",
        "expected":{{"size":3,"modified":{modified}}},"root":true,
        "uploaded":{{"size":1,"modified":{{"secs_since_epoch":1,"nanos_since_epoch":0}}}}}}"#
    );
    fs::write(folder.join("edit.json"), record).unwrap();
    // Without `sudo` it would go through, as in a folder of the account's own.
    world.server().sudo.unwritable.lock().unwrap().clear();
    let mut app = world.start(cx);

    app.click("dialog-confirm");
    app.wait();

    assert!(asks(&mut app), "not replaced without sudo");
    assert_eq!(world.server().content(HIDDEN), b"old");
    give(&mut app, WORD);
    assert_eq!(world.server().content(HIDDEN), b"from before");
}

//! Finding, offering and loading a newer version of Sluice.

use std::sync::atomic::Ordering;

use crate::common::{self, App, World};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

const NEWER: &str = "99.0.0";

/// A saved server, so that the server form does not lie over the window at the start.
fn world() -> World {
    let world = World::new();
    world.seed_server();
    world.seed_known_key(common::FINGERPRINT);
    world.releases.offer(NEWER);
    world
}

fn offered(app: &mut App) -> bool {
    app.has("update-now")
}

fn setup_waits(world: &World) -> Option<String> {
    let setup = world.setup.lock().unwrap();
    let name = setup.as_ref()?.file_name()?.to_string_lossy();
    Some(name.into_owned())
}

fn says(app: &mut App, part: &str) -> bool {
    app.listen();
    app.heard().says_part(part)
}

fn open_from_help(app: &mut App, entry: &str) {
    app.click("menu-help");
    app.choose(entry);
}

#[gpui_kit::test]
fn a_newer_version_is_offered_at_the_start_with_its_notes(cx: &mut TestAppContext) {
    let world = world();

    let mut app = world.start(cx);

    assert!(offered(&mut app));
    assert!(says(&mut app, "Sluice 99.0.0 ist verfügbar"));
    assert!(says(&mut app, "With code in it"));
}

#[gpui_kit::test]
fn nothing_is_said_without_a_newer_version_or_without_internet(cx: &mut TestAppContext) {
    let world = world();
    world.releases.offline.store(true, Ordering::Relaxed);

    let mut app = world.start(cx);

    assert_eq!(world.releases.asked.load(Ordering::Relaxed), 1);
    assert!(!offered(&mut app) && !app.has("update-ok") && !app.has("update-retry"));
}

#[gpui_kit::test]
fn a_switched_off_check_asks_nobody(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"no_update_check":true}"#);

    let mut app = world.start(cx);

    assert_eq!(world.releases.asked.load(Ordering::Relaxed), 0);
    assert!(!offered(&mut app));
}

#[gpui_kit::test]
fn later_puts_the_offer_away_until_the_next_start(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    app.click("update-later");

    assert!(!offered(&mut app));
    assert_eq!(world.saved("settings.json"), "");
}

#[gpui_kit::test]
fn a_skipped_version_is_not_offered_again_but_found_by_hand(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    app.click("update-skip");

    assert!(!offered(&mut app));
    assert_eq!(App::saved_setting(&world, "/skipped_update"), NEWER);

    open_from_help(&mut app, "Nach Updates suchen");

    assert!(offered(&mut app));
}

#[gpui_kit::test]
fn a_skipped_version_stays_away_at_the_next_start(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"skipped_update":"99.0.0"}"#);

    let mut app = world.start(cx);

    assert!(!offered(&mut app));
}

#[gpui_kit::test]
fn a_search_by_hand_says_when_sluice_is_up_to_date(cx: &mut TestAppContext) {
    let world = world();
    world.releases.offer("0.0.1");
    let mut app = world.start(cx);

    open_from_help(&mut app, "Nach Updates suchen");

    assert!(says(&mut app, "ist auf dem neuesten Stand"));
    app.click("update-ok");
    assert!(!app.has("update-ok"));
}

#[gpui_kit::test]
fn a_search_by_hand_without_internet_says_so_and_can_be_repeated(cx: &mut TestAppContext) {
    let world = world();
    world.releases.offline.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    open_from_help(&mut app, "Nach Updates suchen");

    assert!(says(&mut app, "konnte nicht gesucht werden"));
    world.releases.offline.store(false, Ordering::Relaxed);
    app.click("update-retry");
    assert!(offered(&mut app));
}

#[gpui_kit::test]
fn the_offer_waits_behind_another_dialog(cx: &mut TestAppContext) {
    // Without a server the form for one is open at the start.
    let world = World::new();
    world.releases.offer(NEWER);

    let mut app = world.start(cx);

    assert!(!offered(&mut app));
    app.press("escape");
    assert!(offered(&mut app));
}

#[gpui_kit::test]
fn a_verified_update_closes_sluice_and_hands_setup_over(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    app.click("update-now");
    app.wait();

    assert_eq!(
        setup_waits(&world).as_deref(),
        Some("Sluice-99.0.0-setup.exe")
    );
}

#[gpui_kit::test]
fn a_download_shows_its_progress_and_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world();
    world.releases.hold();
    let mut app = world.start(cx);

    app.click("update-now");

    assert!(app.has("update-progress"));
    assert!(says(&mut app, "Wird geladen, 48 %") || says(&mut app, "Wird geladen, 50 %"));
    app.click("update-cancel");
    world.releases.release();
    app.wait();

    assert!(!app.has("update-progress") && !offered(&mut app));
    assert_eq!(setup_waits(&world), None);
}

#[gpui_kit::test]
fn a_download_that_fails_the_check_starts_nothing(cx: &mut TestAppContext) {
    let world = world();
    world.releases.tampered.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    app.click("update-now");
    app.wait();

    assert!(says(&mut app, "ließ sich nicht prüfen"));
    assert_eq!(setup_waits(&world), None);
    assert!(app.has("update-retry") && app.has("update-page"));
    world.releases.tampered.store(false, Ordering::Relaxed);
    app.click("update-retry");
    app.wait();
    assert!(setup_waits(&world).is_some());
}

/// The server holds an upload, so that quitting has to ask.
fn uploading<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    std::fs::write(world.site().join("a.txt"), "local").unwrap();
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    app.click("update-later");
    app.click(("server", 0_usize));
    app.click(("local-files", 0_usize));
    app.click("upload");
    open_from_help(&mut app, "Nach Updates suchen");
    app
}

#[gpui_kit::test]
fn a_running_transfer_is_asked_about_first_and_cancel_keeps_sluice_open(cx: &mut TestAppContext) {
    let world = world();
    let mut app = uploading(&world, cx);

    app.click("update-now");
    app.wait();

    assert!(app.has("dialog-confirm"), "the question of quitting");
    app.click("dialog-cancel");
    assert_eq!(setup_waits(&world), None);
    assert!(!app.has("dialog-confirm"));
    // What was found is still there to install later.
    open_from_help(&mut app, "Nach Updates suchen");
    assert!(offered(&mut app));
}

#[gpui_kit::test]
fn a_running_transfer_ends_before_setup_is_handed_over(cx: &mut TestAppContext) {
    let world = world();
    let mut app = uploading(&world, cx);

    app.click("update-now");
    app.wait();
    app.click("dialog-confirm");
    assert_eq!(setup_waits(&world), None, "still clearing up");
    world.server().release();
    app.wait();

    assert!(setup_waits(&world).is_some());
}

#[gpui_kit::test]
fn the_portable_program_opens_the_release_page(cx: &mut TestAppContext) {
    let world = world();
    world.installer.portable.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    assert!(says(&mut app, "tragbare Sluice"));
    app.click("update-now");

    let opened = app.cx.cx.opened_url();
    assert_eq!(
        opened.as_deref(),
        Some("https://github.com/kiranfin/Sluice/releases/tag/v99.0.0")
    );
    assert!(!offered(&mut app));
    assert_eq!(setup_waits(&world), None);
}

#[gpui_kit::test]
fn the_settings_search_now_and_show_what_they_found(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"no_update_check":true}"#);
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app.press("ctrl-,");
    app.click(("settings-page", 5_usize));

    app.click("check-now");

    assert!(says(&mut app, "Sluice 99.0.0 ist verfügbar"));
    assert!(!offered(&mut app), "not over the settings");
    app.click("show-update");
    assert!(offered(&mut app));
}

#[gpui_kit::test]
fn the_check_at_the_start_is_switched_in_the_settings(cx: &mut TestAppContext) {
    let world = world();
    world.releases.offer("0.0.1");
    let mut app = world.start(cx);
    app.click(("server", 0_usize));
    app.press("ctrl-,");
    app.click(("settings-page", 5_usize));

    app.click("check-at-start");

    assert_eq!(App::saved_setting(&world, "/no_update_check"), true);
}

#[gpui_kit::test]
fn the_dialog_is_used_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    // It starts on the button that does no harm.
    assert!(app.has_keyboard("update-later"));
    app.press("shift-tab");
    app.press("shift-tab");
    assert!(app.has_keyboard("update-now"));
    app.press("enter");
    app.wait();

    assert!(setup_waits(&world).is_some());
}

#[gpui_kit::test]
fn escape_is_later(cx: &mut TestAppContext) {
    let world = world();
    let mut app = world.start(cx);

    app.press("escape");

    assert!(!offered(&mut app));
}

#[gpui_kit::test]
fn the_offer_is_spoken_in_english_too(cx: &mut TestAppContext) {
    let world = world();
    world.seed("settings.json", r#"{"language":"English"}"#);

    let mut app = world.start(cx);

    assert!(says(&mut app, "Update available"));
    assert!(says(&mut app, "Sluice 99.0.0 is available"));
    let label = app.cx.update(|window, _| {
        let button = window.find("update-now");
        button.label().unwrap_or_default().to_owned()
    });
    assert_eq!(label, "Update now");
}

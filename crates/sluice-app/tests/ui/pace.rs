//! How fast the queue goes, and the message once it has ended.

use std::{sync::atomic::Ordering, time::Duration};

use crate::common::{self, App, World};
use gpui_kit::{SystemNotificationResponse, TestAppContext};

/// Connected, with one new file of 20 MB whose upload waits for [`release`].
fn uploading<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.write_local("new.bin", &"x".repeat(20_000_000));
    world.server().held.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);
    // A test window does not come up in front by itself.
    app.cx.update(|window, _| window.activate_window());
    app.settle();
    app.click(("server", 0_usize));
    app.click("upload-all");
    app
}

/// Another program comes in front.
fn leave(app: &mut App) {
    app.cx.deactivate_window();
    assert!(!app.cx.update(|window, _| window.is_window_active()));
}

fn pass(app: &mut App, seconds: u64) {
    app.cx
        .executor()
        .advance_clock(Duration::from_secs(seconds));
    app.settle();
}

fn release(world: &World, app: &mut App) {
    world.server().release();
    app.wait();
}

fn status(app: &mut App) -> String {
    app.cx.update(|window, _| {
        let status = gpui_kit::test::TestWindowExt::find(window, "transfer-status");
        status.label().unwrap_or_default().to_owned()
    })
}

/// Heading and text of every message shown so far.
fn messages(app: &mut App) -> Vec<(String, String)> {
    let shown = app.cx.shown_system_notifications();
    let texts = |one: gpui_kit::SystemNotification| (one.title.to_string(), one.body.to_string());
    shown.into_iter().map(texts).collect()
}

#[gpui_kit::test]
fn the_status_bar_tells_the_speed_and_after_a_while_the_time_left(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = uploading(&world, cx);
    assert_eq!(status(&mut app), "1 Übertragung");

    for second in 1..=5 {
        world.server().advance(1_000_000);
        pass(&mut app, 1);
        if second == 2 {
            let early = status(&mut app);
            assert!(early.ends_with("KB/s"), "no guess so early: {early}");
        }
    }

    let later = status(&mut app);
    assert!(later.contains("KB/s, noch etwa 30 Sek."), "{later}");
    release(&world, &mut app);
    assert!(!app.has("transfer-status"));
}

#[gpui_kit::test]
fn a_long_queue_in_the_background_ends_with_a_message(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = uploading(&world, cx);
    leave(&mut app);
    pass(&mut app, 11);
    release(&world, &mut app);

    let expected = ("Übertragung fertig", "1 Datei ist auf web angekommen.");
    let expected = (expected.0.to_owned(), expected.1.to_owned());
    assert_eq!(messages(&mut app), [expected]);

    app.cx
        .simulate_system_notification_response(SystemNotificationResponse {
            tag: "transfers".into(),
            action_id: None,
        });
    app.settle();
    assert!(app.cx.update(|window, _| window.is_window_active()));
}

#[gpui_kit::test]
fn a_short_queue_says_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = uploading(&world, cx);
    leave(&mut app);
    pass(&mut app, 3);
    release(&world, &mut app);

    assert_eq!(messages(&mut app), Vec::new());
}

#[gpui_kit::test]
fn a_window_in_front_needs_no_message(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = uploading(&world, cx);
    pass(&mut app, 11);
    release(&world, &mut app);

    assert_eq!(messages(&mut app), Vec::new());
}

#[gpui_kit::test]
fn the_message_can_be_switched_off(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed("settings.json", r#"{"no_queue_message":true}"#);
    let mut app = uploading(&world, cx);
    leave(&mut app);
    pass(&mut app, 11);
    release(&world, &mut app);

    assert_eq!(messages(&mut app), Vec::new());
}

#[gpui_kit::test]
fn a_queue_that_only_waits_for_an_answer_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    world.server().direct_only.store(true, Ordering::Relaxed);
    let mut app = uploading(&world, cx);
    leave(&mut app);
    pass(&mut app, 11);
    release(&world, &mut app);

    let shown = messages(&mut app);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, "Sluice wartet auf dich");
    assert_eq!(shown[0].1, "1 Datei für web wartet auf deine Antwort.");
}

#[gpui_kit::test]
fn a_file_that_is_copied_twice_counts_once(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = uploading(&world, cx);
    world.write_local("new.bin", "newer text");
    app.click(("local-files", 0_usize));
    app.click("upload");
    leave(&mut app);
    pass(&mut app, 11);
    release(&world, &mut app);

    assert_eq!(world.server().copies.load(Ordering::Relaxed), 2);
    let shown = messages(&mut app);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].1, "1 Datei ist auf web angekommen.");
}

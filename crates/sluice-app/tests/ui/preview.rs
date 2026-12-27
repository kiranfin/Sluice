//! The preview of pictures.

use std::{fs, io::Cursor, sync::atomic::Ordering};

use crate::{
    common::{
        App, World,
        server::{Node, SEEDED},
    },
    editor::{connected, copies, world},
};
use gpui_kit::{
    ElementId, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, point, px,
    test::TestWindowExt as _,
};
use image::{ImageFormat, Rgba, RgbaImage};

const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"16\">\
                     <rect width=\"24\" height=\"16\" fill=\"#3366cc\"/></svg>";

fn png(width: u32, height: u32) -> Vec<u8> {
    let picture = RgbaImage::from_pixel(width, height, Rgba([10, 120, 60, 200]));
    let mut content = Cursor::new(Vec::new());
    picture.write_to(&mut content, ImageFormat::Png).unwrap();
    content.into_inner()
}

/// A connected app whose folder of this PC holds these files.
fn with_files<'a>(files: &[(&str, &[u8])], cx: &'a mut TestAppContext) -> (World, App<'a>) {
    let world = world(b"server");
    for (name, content) in files {
        fs::write(world.site().join(name), content).unwrap();
    }
    let app = connected(&world, cx);
    (world, app)
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn a_double_click_on_a_picture_shows_it(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("shot.png", &png(40, 30))], cx);

    app.double_click(("local-files", 0_usize));

    assert_eq!(label(&mut app, "preview-pixels"), "40 × 30 Pixel");
    assert_eq!(label(&mut app, "preview-kind"), "PNG");
    assert_eq!(label(&mut app, "preview-place"), "1 von 1");
    // Fitted, a small picture is not blown up.
    assert_eq!(label(&mut app, "preview-picture"), "40 × 30");
    assert!(!app.has("editor-save"));
    assert!(!app.has("preview-download"), "it is on this PC already");
    app.press("escape");
    assert!(!app.has("preview-picture"));
}

#[gpui_kit::test]
fn zooming_goes_from_step_to_step(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("shot.png", &png(40, 30))], cx);
    app.double_click(("local-files", 0_usize));
    assert_eq!(label(&mut app, "preview-zoom"), "100 %");

    app.press("+");
    assert_eq!(label(&mut app, "preview-zoom"), "150 %");
    assert_eq!(label(&mut app, "preview-picture"), "60 × 45");
    app.click("preview-smaller");
    app.press("-");
    assert_eq!(label(&mut app, "preview-zoom"), "66 %");
    app.press("1");
    assert_eq!(label(&mut app, "preview-picture"), "40 × 30");
    app.press("0");
    assert_eq!(label(&mut app, "preview-zoom"), "100 %");
}

#[gpui_kit::test]
fn a_picture_larger_than_the_room_is_moved_by_dragging(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("wide.png", &png(3000, 2000))], cx);
    app.double_click(("local-files", 0_usize));
    app.press("1");
    let corner = |app: &mut App<'_>| {
        app.cx
            .update(|window, _| window.find("preview-picture").bounds().origin)
    };
    let before = corner(&mut app);

    app.drag_by("preview-stage", -200., -150.);

    let after = corner(&mut app);
    assert_eq!(after.x - before.x, px(-200.));
    assert_eq!(after.y - before.y, px(-150.));
    app.drag_by("preview-stage", 500., 500.);
    assert_eq!(corner(&mut app), before, "not beyond its edge");
}

#[gpui_kit::test]
fn the_wheel_zooms_only_with_ctrl(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("wide.png", &png(3000, 2000))], cx);
    app.double_click(("local-files", 0_usize));
    app.press("1");

    turn(&mut app, 1., Modifiers::control());
    assert_eq!(label(&mut app, "preview-zoom"), "150 %");
    turn(&mut app, -1., Modifiers::control());
    assert_eq!(label(&mut app, "preview-zoom"), "100 %");
    turn(&mut app, -1., Modifiers::none());
    assert_eq!(label(&mut app, "preview-zoom"), "100 %", "it only scrolls");
}

/// Turns the wheel one notch over the middle of the picture.
fn turn(app: &mut App<'_>, notches: f32, modifiers: Modifiers) {
    let position = app
        .cx
        .update(|window, _| window.find("preview-stage").bounds().center());
    app.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., notches)),
        modifiers,
        ..ScrollEvent::default()
    });
    app.settle();
}

#[gpui_kit::test]
fn the_arrows_page_through_the_filtered_list_and_the_selection_follows(cx: &mut TestAppContext) {
    let files: [(&str, &[u8]); 4] = [
        ("logo.png", &png(4, 4)),
        ("shot-1.png", &png(10, 10)),
        ("shot-2.png", &png(20, 20)),
        ("shot.txt", b"not a picture"),
    ];
    let (_world, mut app) = with_files(&files, cx);
    app.click(("local-files", 0_usize));
    app.press("ctrl-f");
    app.cx.update(|window, cx| window.input("shot", cx));
    app.settle();

    app.double_click(("local-files", 0_usize));
    assert_eq!(label(&mut app, "preview-place"), "1 von 2");
    app.press("left");
    assert_eq!(label(&mut app, "preview-place"), "1 von 2", "the first one");
    app.press("right");
    assert_eq!(label(&mut app, "preview-place"), "2 von 2");
    assert_eq!(label(&mut app, "preview-pixels"), "20 × 20 Pixel");
    app.press("right");
    assert_eq!(label(&mut app, "preview-place"), "2 von 2", "the last one");

    app.press("escape");
    // The keyboard is back in the list, on the picture that was looked at last.
    app.press("enter");
    assert_eq!(label(&mut app, "preview-pixels"), "20 × 20 Pixel");
    app.click("preview-before");
    assert_eq!(label(&mut app, "preview-pixels"), "10 × 10 Pixel");
}

#[gpui_kit::test]
fn a_server_picture_is_fetched_and_the_copy_removed(cx: &mut TestAppContext) {
    let world = world(b"server");
    world.server().write("/srv/photo.png", &png(30, 20));
    let mut app = connected(&world, cx);

    // Behind the folder and `nginx.conf`, which the other tests of the editor use.
    app.double_click(("remote-files", 3_usize));

    assert_eq!(label(&mut app, "preview-pixels"), "30 × 20 Pixel");
    assert_eq!(world.server().transfers(), 1);
    assert_eq!(copies(&world), 0, "nothing is left on this PC");
    app.click("preview-download");
    assert!(!app.has("preview-picture"));
    assert!(world.site().join("photo.png").exists());
}

#[gpui_kit::test]
fn a_lost_connection_can_be_tried_again(cx: &mut TestAppContext) {
    let world = world(b"server");
    world.server().write("/srv/photo.png", &png(30, 20));
    let mut app = connected(&world, cx);
    world.server().lost.store(true, Ordering::Relaxed);
    app.double_click(("remote-files", 3_usize));
    assert!(app.has("preview-again"));
    assert!(app.has("preview-fetch"), "it can still be downloaded later");

    world.server().lost.store(false, Ordering::Relaxed);
    app.click("preview-again");

    assert_eq!(label(&mut app, "preview-pixels"), "30 × 20 Pixel");
}

#[gpui_kit::test]
fn a_file_that_may_not_be_read_is_not_offered_for_download(cx: &mut TestAppContext) {
    let world = world(b"server");
    world.server().write("/srv/photo.png", &png(30, 20));
    let mut app = connected(&world, cx);
    let refused = &world.server().refused;
    refused.lock().unwrap().insert("photo.png".to_owned());

    app.double_click(("remote-files", 3_usize));

    assert!(app.has("preview-again"));
    assert!(!app.has("preview-fetch"));
}

#[gpui_kit::test]
fn a_download_for_the_preview_can_be_cancelled(cx: &mut TestAppContext) {
    let world = world(b"server");
    world.server().write("/srv/photo.png", &png(30, 20));
    let mut app = connected(&world, cx);
    world.server().held.store(true, Ordering::Relaxed);
    app.double_click(("remote-files", 3_usize));
    assert!(app.has("preview-loading"));

    app.click("preview-cancel");

    assert!(!app.has("preview-loading"));
    world.server().release();
    app.settle();
    assert!(!app.has("preview-picture"));
    assert_eq!(copies(&world), 0, "nothing is left on this PC");
}

#[gpui_kit::test]
fn a_file_that_is_too_large_is_not_even_fetched(cx: &mut TestAppContext) {
    let world = world(b"server");
    let huge = Node {
        folder: false,
        size: 60 * 1024 * 1024,
        modified: SEEDED,
        mode: 0o644,
        link: false,
    };
    world.server().put("/srv/photo.png", huge);
    let mut app = connected(&world, cx);

    app.double_click(("remote-files", 3_usize));

    assert!(app.has("preview-refused"));
    assert!(app.has("preview-fetch"), "it can still be downloaded");
    assert!(!app.has("preview-again"));
    assert_eq!(world.server().transfers(), 0);
}

#[gpui_kit::test]
fn a_file_that_is_no_picture_is_said_to_be_so(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("broken.png", b"just words")], cx);

    app.double_click(("local-files", 0_usize));

    assert!(app.has("preview-refused"));
    assert!(!app.has("preview-pixels"));
    assert!(!app.has("preview-larger"), "nothing to zoom");
    app.press("escape");
    assert!(!app.has("preview-refused"));
}

#[gpui_kit::test]
fn vector_graphics_are_drawn_and_open_as_text(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("sign.svg", SVG)], cx);

    // Drawn by a second process of Sluice.
    app.double_click(("local-files", 0_usize));
    assert_eq!(label(&mut app, "preview-kind"), "SVG");
    assert_eq!(label(&mut app, "preview-pixels"), "24 × 16 Pixel");
    app.press("+");
    assert_eq!(label(&mut app, "preview-picture"), "36 × 24");

    app.press("f4");
    assert!(app.has("editor-save"));
    assert!(!app.has("preview-picture"));
}

#[gpui_kit::test]
fn f4_leaves_a_raster_picture_alone(cx: &mut TestAppContext) {
    let (_world, mut app) = with_files(&[("shot.png", &png(4, 4))], cx);

    app.click(("local-files", 0_usize));
    app.press("f4");

    assert!(!app.has("editor-save"));
    assert!(!app.has("preview-picture"));
}

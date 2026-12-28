use std::{fmt::Write as _, fs, path::PathBuf};

use image::{ImageEncoder as _, Rgba, RgbaImage, codecs::png::PngEncoder};

use super::*;

/// A small red picture.
fn red() -> Vec<u8> {
    let picture = RgbaImage::from_pixel(4, 4, Rgba([255, 0, 0, 255]));
    let mut content = Vec::new();
    let color = image::ExtendedColorType::Rgba8;
    PngEncoder::new(&mut content)
        .write_image(&picture, 4, 4, color)
        .unwrap();
    content
}

fn showing(href: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">\
         <image href=\"{href}\" width=\"10\" height=\"10\"/></svg>"
    )
}

fn inside(kind: &str, content: &[u8]) -> String {
    let mut url = format!("data:{kind},");
    for byte in content {
        write!(url, "%{byte:02x}").unwrap();
    }
    url
}

/// Whether anything at all was painted.
fn paints(svg: &str) -> bool {
    let drawing = draw(svg.as_bytes(), 1.).unwrap();
    drawing.pixels.iter().any(|&byte| byte != 0)
}

#[test]
fn a_picture_inside_the_graphics_is_drawn() {
    assert!(paints(&showing(&inside("image/png", &red()))));
}

#[test]
fn a_file_the_graphics_name_is_not_opened() {
    let folder: PathBuf = std::env::temp_dir().join(format!("sluice-svg-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let picture = folder.join("red.png");
    fs::write(&picture, red()).unwrap();
    let path = picture.display().to_string();
    let slashed = path.replace('\\', "/");

    for href in [path.as_str(), slashed.as_str(), "red.png", "../red.png"] {
        assert!(!paints(&showing(href)), "{href}");
    }
    assert!(!paints(&showing(&format!("file:///{slashed}"))));
    // Looking for it would already contact that server.
    assert!(!paints(&showing(r"\\sluice.invalid\share\red.png")));
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn what_is_embedded_has_the_same_limits() {
    // Claims far more pixels than are decoded.
    let mut huge = red();
    huge[16..24].copy_from_slice(&[0, 0, 0x75, 0x30, 0, 0, 0x75, 0x30]);
    assert!(!paints(&showing(&inside("image/png", &huge))));

    let nested = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"4\">\
                  <rect width=\"4\" height=\"4\"/></svg>";
    assert!(!paints(&showing(&inside(
        "image/svg+xml",
        nested.as_bytes()
    ))));
}

#[test]
fn compressed_graphics_are_not_unpacked() {
    assert!(draw(b"\x1f\x8b\x08\0\0\0\0\0", 1.).is_none());
    assert!(draw(b"<svg", 1.).is_none());
}

#[test]
fn the_size_follows_what_is_asked_for_within_the_limits() {
    let square = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\"/>";
    let drawing = draw(square.as_bytes(), 2.).unwrap();
    assert_eq!((drawing.wide, drawing.high), (200, 100));
    assert!((drawing.width - 100.).abs() < f32::EPSILON);
    let drawing = draw(square.as_bytes(), 1000.).unwrap();
    assert!(drawing.wide <= 8192);
}

use super::*;

#[test]
fn the_kind_comes_from_the_first_bytes() {
    let cases: [(&[u8], Option<PictureKind>); 12] = [
        (b"\x89PNG\r\n\x1a\nrest", Some(PictureKind::Png)),
        (b"\xff\xd8\xff\xe0rest", Some(PictureKind::Jpeg)),
        (b"GIF89arest", Some(PictureKind::Gif)),
        (b"RIFF\x10\0\0\0WEBPVP8 ", Some(PictureKind::WebP)),
        (b"\0\0\x01\0\x01\0", Some(PictureKind::Ico)),
        (b"\xef\xbb\xbf\n <svg/>", Some(PictureKind::Svg)),
        (b"<?xml version=\"1.0\"?><svg/>", Some(PictureKind::Svg)),
        (b"\0\0\0\x20ftypavifmif1", Some(PictureKind::Avif)),
        (b"BM\x36\0", Some(PictureKind::Bmp)),
        (b"<html><body></body></html>", None),
        (b"text with <svg/> in it", None),
        // Compressed SVG.
        (b"\x1f\x8b\x08\0", None),
    ];
    for (content, kind) in cases {
        assert_eq!(PictureKind::of(content), kind, "{content:?}");
    }
    assert!(!PictureKind::Avif.is_shown());
    assert!(PictureKind::Ico.is_shown());
}

#[test]
fn svg_may_be_smaller_than_other_pictures() {
    assert_eq!(most_picture_bytes("logo.SVG"), MOST_SVG_BYTES);
    assert_eq!(most_picture_bytes("photo.jpg"), MOST_PICTURE_BYTES);
    assert!(is_picture("photo.JPG") && is_picture("a.svg") && !is_picture("a.txt"));
}

#[test]
fn pixels_are_counted_without_overflow() {
    assert!(within_pixels(10_000, 5_000));
    assert!(!within_pixels(10_000, 5_001));
    assert!(!within_pixels(u32::MAX, u32::MAX));
}

#[test]
fn a_long_side_is_scaled_down_with_its_shape() {
    assert_eq!(shrunk(8192, 100), None);
    assert_eq!(shrunk(16_384, 1_000), Some((8192, 500)));
    assert_eq!(shrunk(100, 12_000), Some((68, 8192)));
    assert_eq!(shrunk(100_000, 1), Some((8192, 1)));
}

#[test]
fn vector_graphics_are_not_drawn_beyond_the_limits() {
    assert!((drawn_scale(100., 100., 2.) - 2.).abs() < f32::EPSILON);
    assert!(drawn_scale(1000., 10., 100.) * 1000. <= 8192.5);
    let scale = drawn_scale(5000., 5000., 4.);
    assert!(5000. * scale * 5000. * scale <= 50_000_000.);
}

#[test]
fn a_cut_off_jpeg_is_told_from_a_whole_one() {
    // A part with a length that holds an end marker of its own, then the data.
    let whole = [
        0xff, 0xd8, 0xff, 0xe1, 0x00, 0x04, 0xff, 0xd9, 0xff, 0xda, 0x00, 0x02, 0x12, 0xff, 0x00,
        0xff, 0xd0, 0x34, 0xff, 0xd9,
    ];
    assert!(jpeg_is_complete(&whole));
    assert!(!jpeg_is_complete(&whole[..whole.len() - 2]));
    assert!(!jpeg_is_complete(&whole[..10]));
    let trailing: Vec<u8> = whole.iter().chain(b"more").copied().collect();
    assert!(
        jpeg_is_complete(&trailing),
        "what follows the end does not matter"
    );
}

#[test]
fn fitting_never_enlarges() {
    assert!((fit_scale((1000., 500.), (500., 500.)) - 0.5).abs() < f32::EPSILON);
    assert!((fit_scale((16., 16.), (500., 500.)) - 1.).abs() < f32::EPSILON);
    assert!(fit_scale((1000., 500.), (0., 0.)) > 0.);
}

#[test]
fn zooming_goes_from_step_to_step() {
    assert_eq!(zoom_step(41.7, true), Some(50));
    assert_eq!(zoom_step(41.7, false), Some(33));
    assert_eq!(zoom_step(100., true), Some(150));
    assert_eq!(zoom_step(100.2, false), Some(66));
    assert_eq!(zoom_step(800., true), None);
    assert_eq!(zoom_step(4., false), None);
}

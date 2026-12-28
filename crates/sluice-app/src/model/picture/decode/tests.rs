use std::io::Cursor;

use image::{
    Delay, ImageEncoder as _, Rgba, codecs::gif::GifEncoder, codecs::jpeg::JpegEncoder,
    codecs::png::PngEncoder,
};

use super::*;

fn png(width: u32, height: u32) -> Vec<u8> {
    let picture = RgbaImage::from_pixel(width, height, Rgba([200, 10, 30, 255]));
    let mut content = Vec::new();
    let encoder = PngEncoder::new(&mut content);
    let color = image::ExtendedColorType::Rgba8;
    encoder.write_image(&picture, width, height, color).unwrap();
    content
}

fn frames(count: usize, side: u32) -> Vec<Frame> {
    let delay = Delay::from_numer_denom_ms(100, 1);
    let frame = |_| Frame::from_parts(RgbaImage::new(side, side), 0, 0, delay);
    (0..count).map(frame).collect()
}

fn gif(count: usize) -> Vec<u8> {
    let mut content = Vec::new();
    let mut encoder = GifEncoder::new(&mut content);
    encoder.encode_frames(frames(count, 8)).unwrap();
    drop(encoder);
    content
}

fn jpeg() -> Vec<u8> {
    let picture = image::RgbImage::from_fn(64, 64, |x, y| {
        image::Rgb([x.to_le_bytes()[0], y.to_le_bytes()[0], 90])
    });
    let mut content = Vec::new();
    picture
        .write_with_encoder(JpegEncoder::new(Cursor::new(&mut content)))
        .unwrap();
    content
}

/// The header of a PNG that claims this size, with the check sum it needs.
fn claiming(width: u32, height: u32) -> Vec<u8> {
    let mut header = b"IHDR".to_vec();
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    let mut sum = !0_u32;
    for &byte in &header {
        sum ^= u32::from(byte);
        for _ in 0..8 {
            sum = (sum >> 1) ^ (0xedb8_8320 * (sum & 1));
        }
    }
    let mut content = b"\x89PNG\r\n\x1a\n\0\0\0\x0d".to_vec();
    content.extend(header);
    content.extend((!sum).to_be_bytes());
    content.extend(b"\0\0\0\0IDAT");
    content
}

#[test]
fn a_picture_comes_out_with_blue_first() {
    let shown = decode(PictureKind::Png, &png(3, 2)).unwrap();
    assert_eq!((shown.width, shown.height), (3, 2));
    assert_eq!(shown.note, None);
    assert_eq!(&shown.image.as_bytes(0).unwrap()[..4], &[30, 10, 200, 255]);
}

#[test]
fn a_header_that_claims_too_much_is_not_decoded() {
    let refused = decode(PictureKind::Png, &claiming(100_000, 100_000));
    let Err(Refusal::TooManyPixels { width, height }) = refused else {
        panic!("decoded");
    };
    assert_eq!((width, height), (100_000, 100_000));
}

#[test]
fn a_cut_off_file_is_said_to_be_so() {
    let whole = png(40, 40);
    let cut = decode(PictureKind::Png, &whole[..whole.len() / 2]);
    assert!(matches!(cut, Err(Refusal::Broken(Some(PictureKind::Png)))));

    let whole = jpeg();
    assert_eq!(decode(PictureKind::Jpeg, &whole).unwrap().note, None);
    let cut = decode(PictureKind::Jpeg, &whole[..whole.len() - 40]).unwrap();
    assert_eq!(cut.note, Some(PictureNote::Incomplete));
}

#[test]
fn an_animation_keeps_its_frames() {
    let shown = decode(PictureKind::Gif, &gif(3)).unwrap();
    assert_eq!(shown.image.frame_count(), 3);
    assert_eq!(shown.note, None);
}

#[test]
fn an_animation_above_the_limit_keeps_only_the_first() {
    let all = |most| {
        let frames = frames(3, 10).into_iter().map(Ok);
        collect(Frames::new(Box::new(frames)), most).unwrap()
    };
    assert_eq!(all(300).frames.len(), 3);
    assert!(!all(300).first_only);
    assert_eq!(all(299).frames.len(), 1);
    assert!(all(299).first_only);
    // A single frame stays, whatever its size.
    assert_eq!(all(1).frames.len(), 1);
}

#[test]
fn a_long_side_is_scaled_down_and_said() {
    let shown = decode(PictureKind::Png, &png(9000, 10)).unwrap();
    assert_eq!((shown.width, shown.height), (9000, 10));
    assert_eq!(shown.note, Some(PictureNote::ScaledDown));
    assert_eq!(i32::from(shown.image.size(0).width), 8192);
}

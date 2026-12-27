//! Drawing vector graphics without opening anything they name.

use std::{
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use image::{ImageFormat, ImageReader};
use resvg::{tiny_skia, usvg};
use sluice_core::{MOST_PIXELS, PictureKind, drawn_scale};

/// What came out of drawing.
pub(super) struct Drawing {
    /// Width of the picture's own size.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// Width of the pixels drawn.
    pub wide: u32,
    /// Their height.
    pub high: u32,
    /// Red, green, blue and alpha of each pixel, the colors already weighted by alpha.
    pub pixels: Vec<u8>,
}

/// Draws `content` with `wanted` pixels per unit of its own size, or fewer if that would be
/// too many. `None` if it cannot be read.
pub(super) fn draw(content: &[u8], wanted: f32) -> Option<Drawing> {
    // Compressed graphics are no text, and are not unpacked.
    let text = std::str::from_utf8(content).ok()?;
    let mut options = options();
    // Loading the fonts takes most of a second, so only where there is something to write.
    if text.contains("<text") || text.contains(":text") {
        options.fontdb_mut().load_system_fonts();
    }
    let tree = usvg::Tree::from_str(text, &options).ok()?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let scale = drawn_scale(width, height, wanted);
    let (wide, high) = (side(width * scale), side(height * scale));
    let mut pixmap = tiny_skia::Pixmap::new(wide, high)?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some(Drawing {
        width,
        height,
        wide,
        high,
        pixels: pixmap.take(),
    })
}

/// A side in whole pixels, at least one.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`drawn_scale` keeps it between nothing and the longest side"
)]
fn side(length: f32) -> u32 {
    (length.round() as u32).max(1)
}

/// The library would open files that the graphics name, and contact the server of a network
/// path. Nothing named is opened here, and what is embedded has a limit on its pixels.
fn options() -> usvg::Options<'static> {
    let room = AtomicU64::new(MOST_PIXELS);
    usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(move |_, data, _| embedded(data, &room)),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    }
}

/// A raster picture inside the graphics, if all of them together stay small enough. Graphics
/// inside graphics are left out, because the library would read those with options of its own.
fn embedded(data: Arc<Vec<u8>>, room: &AtomicU64) -> Option<usvg::ImageKind> {
    type Wrap = fn(Arc<Vec<u8>>) -> usvg::ImageKind;
    let (format, wrap): (ImageFormat, Wrap) = match PictureKind::of(&data)? {
        PictureKind::Png => (ImageFormat::Png, usvg::ImageKind::PNG),
        PictureKind::Jpeg => (ImageFormat::Jpeg, usvg::ImageKind::JPEG),
        PictureKind::Gif => (ImageFormat::Gif, usvg::ImageKind::GIF),
        PictureKind::WebP => (ImageFormat::WebP, usvg::ImageKind::WEBP),
        _ => return None,
    };
    let header = ImageReader::with_format(Cursor::new(data.as_slice()), format);
    let (width, height) = header.into_dimensions().ok()?;
    let pixels = u64::from(width) * u64::from(height);
    room.try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
        left.checked_sub(pixels)
    })
    .ok()?;
    Some(wrap(data))
}

#[cfg(test)]
mod tests;

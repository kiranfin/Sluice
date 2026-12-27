//! Turning the bytes of a raster picture into what the graphics card takes.

use std::{io::Cursor, sync::Arc};

use gpui_kit::RenderImage;
use image::{
    AnimationDecoder as _, DynamicImage, Frame, Frames, ImageDecoder as _, ImageError, ImageFormat,
    ImageReader, ImageResult, Rgba, RgbaImage,
    codecs::{gif::GifDecoder, webp::WebPDecoder},
    imageops,
};
use sluice_core::{MOST_ANIMATION_PIXELS, PictureKind, jpeg_is_complete, shrunk, within_pixels};

use super::{PictureNote, Refusal, ShownPicture};

fn format(kind: PictureKind) -> Option<ImageFormat> {
    match kind {
        PictureKind::Png => Some(ImageFormat::Png),
        PictureKind::Jpeg => Some(ImageFormat::Jpeg),
        PictureKind::Gif => Some(ImageFormat::Gif),
        PictureKind::WebP => Some(ImageFormat::WebP),
        PictureKind::Ico => Some(ImageFormat::Ico),
        PictureKind::Svg | PictureKind::Avif | PictureKind::Bmp => None,
    }
}

/// The frames of a picture, and whether there would have been more.
struct Decoded {
    frames: Vec<Frame>,
    width: u32,
    height: u32,
    first_only: bool,
}

/// Decodes a raster picture, after its size was read from the header and found to be
/// harmless.
pub(super) fn decode(kind: PictureKind, content: &[u8]) -> Result<ShownPicture, Refusal> {
    let format = format(kind).ok_or(Refusal::NotShown(kind))?;
    let broken = |error: ImageError| {
        tracing::warn!(%error, "a picture cannot be decoded");
        Refusal::Broken(Some(kind))
    };
    let header = ImageReader::with_format(Cursor::new(content), format);
    let (width, height) = header.into_dimensions().map_err(broken)?;
    if !within_pixels(width, height) {
        return Err(Refusal::TooManyPixels { width, height });
    }
    let decoded = match animated(kind, content).map_err(broken)? {
        Some(decoded) => decoded,
        None => still(format, content).map_err(broken)?,
    };
    let note = if kind == PictureKind::Jpeg && !jpeg_is_complete(content) {
        Some(PictureNote::Incomplete)
    } else if decoded.first_only {
        Some(PictureNote::FirstFrameOnly)
    } else {
        shrunk(decoded.width, decoded.height).map(|_| PictureNote::ScaledDown)
    };
    Ok(ShownPicture {
        image: ready(decoded.frames),
        width: decoded.width,
        height: decoded.height,
        kind,
        note,
        vector: None,
    })
}

/// One frame, turned as the camera noted it.
fn still(format: ImageFormat, content: &[u8]) -> ImageResult<Decoded> {
    let mut decoder = ImageReader::with_format(Cursor::new(content), format).into_decoder()?;
    let turn = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(turn);
    Ok(Decoded {
        width: picture.width(),
        height: picture.height(),
        frames: vec![Frame::new(picture.into_rgba8())],
        first_only: false,
    })
}

/// The frames of a GIF or an animated WebP; `None` for what does not move.
fn animated(kind: PictureKind, content: &[u8]) -> ImageResult<Option<Decoded>> {
    let frames = match kind {
        PictureKind::Gif => GifDecoder::new(Cursor::new(content))?.into_frames(),
        PictureKind::WebP => {
            let mut decoder = WebPDecoder::new(Cursor::new(content))?;
            if !decoder.has_animation() {
                return Ok(None);
            }
            decoder.set_background_color(Rgba([0; 4]))?;
            decoder.into_frames()
        }
        _ => return Ok(None),
    };
    collect(frames, MOST_ANIMATION_PIXELS).map(Some)
}

/// Reads frame after frame, and gives up all but the first one if they get too large.
fn collect(frames: Frames, most: u64) -> ImageResult<Decoded> {
    let mut kept: Vec<Frame> = Vec::new();
    let mut pixels = 0_u64;
    let mut first_only = false;
    for frame in frames {
        let frame = frame?;
        let buffer = frame.buffer();
        pixels += u64::from(buffer.width()) * u64::from(buffer.height());
        if pixels > most && !kept.is_empty() {
            kept.truncate(1);
            first_only = true;
            break;
        }
        kept.push(frame);
    }
    let (width, height) = kept
        .first()
        .map_or((0, 0), |frame| frame.buffer().dimensions());
    Ok(Decoded {
        frames: kept,
        width,
        height,
        first_only,
    })
}

/// Scales sides down that are too long and puts the channels in the order GPUI reads.
fn ready(frames: Vec<Frame>) -> Arc<RenderImage> {
    let frames = frames.into_iter().map(|frame| {
        let (left, top, delay) = (frame.left(), frame.top(), frame.delay());
        let mut buffer: RgbaImage = frame.into_buffer();
        if let Some((width, height)) = shrunk(buffer.width(), buffer.height()) {
            buffer = imageops::thumbnail(&buffer, width, height);
        }
        for pixel in buffer.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Frame::from_parts(buffer, left, top, delay)
    });
    Arc::new(RenderImage::new(frames.collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests;

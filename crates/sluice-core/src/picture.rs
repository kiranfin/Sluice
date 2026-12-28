//! What the preview takes for a picture, and how large it may be.

use crate::FileKind;

/// Files beyond this are not shown. Known before anything is downloaded.
pub const MOST_PICTURE_BYTES: u64 = 50 * 1024 * 1024;
/// SVG is text that has to be worked through, so it may be much smaller.
pub const MOST_SVG_BYTES: u64 = 2 * 1024 * 1024;
/// Read from the header before anything is decoded: a tiny file can claim any size.
pub const MOST_PIXELS: u64 = 50_000_000;
/// All frames of an animation together. Beyond it only the first one is shown.
pub const MOST_ANIMATION_PIXELS: u64 = 100_000_000;
/// Longer sides are scaled down, because the graphics card takes no larger textures.
pub const LONGEST_SIDE: u32 = 8192;
/// The steps of zooming, in percent of the picture's own size.
const ZOOM_STEPS: [u16; 12] = [5, 10, 25, 33, 50, 66, 100, 150, 200, 300, 400, 800];

/// What a file is by its first bytes. The name is not trusted for this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// WebP.
    WebP,
    /// Windows icon.
    Ico,
    /// Vector graphics written as text.
    Svg,
    /// Known, but not shown.
    Avif,
    /// Known, but not shown.
    Bmp,
}

impl PictureKind {
    /// The kind `content` begins like, if it is a picture Sluice knows.
    #[must_use]
    pub fn of(content: &[u8]) -> Option<Self> {
        match content {
            [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => Some(Self::Png),
            [0xff, 0xd8, 0xff, ..] => Some(Self::Jpeg),
            [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some(Self::Gif),
            [
                b'R',
                b'I',
                b'F',
                b'F',
                _,
                _,
                _,
                _,
                b'W',
                b'E',
                b'B',
                b'P',
                ..,
            ] => Some(Self::WebP),
            [0, 0, 1, 0, ..] => Some(Self::Ico),
            [
                _,
                _,
                _,
                _,
                b'f',
                b't',
                b'y',
                b'p',
                b'a',
                b'v',
                b'i',
                b'f' | b's',
                ..,
            ] => Some(Self::Avif),
            [b'B', b'M', ..] => Some(Self::Bmp),
            _ => is_svg(content).then_some(Self::Svg),
        }
    }

    /// The name of the format, as it is written.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Gif => "GIF",
            Self::WebP => "WebP",
            Self::Ico => "ICO",
            Self::Svg => "SVG",
            Self::Avif => "AVIF",
            Self::Bmp => "BMP",
        }
    }

    /// Whether the preview draws this kind.
    #[must_use]
    pub fn is_shown(self) -> bool {
        !matches!(self, Self::Avif | Self::Bmp)
    }
}

/// Markup with an `svg` element. Compressed SVG is left out on purpose: a small file of it
/// can hold gigabytes.
fn is_svg(content: &[u8]) -> bool {
    let text = content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content);
    let start = text.iter().position(|byte| !byte.is_ascii_whitespace());
    start.is_some_and(|at| text[at] == b'<') && text.windows(4).any(|part| part == b"<svg")
}

/// Whether a file of this name is shown in the preview rather than in the editor.
#[must_use]
pub fn is_picture(name: &str) -> bool {
    FileKind::of(name, false) == FileKind::Image
}

/// Whether a file of this name is a picture that is written as text.
#[must_use]
pub fn is_vector(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, end)| end.eq_ignore_ascii_case("svg"))
}

/// The largest file of this name the preview reads.
#[must_use]
pub fn most_picture_bytes(name: &str) -> u64 {
    if is_vector(name) {
        MOST_SVG_BYTES
    } else {
        MOST_PICTURE_BYTES
    }
}

/// Whether a picture of this size is decoded at all.
#[must_use]
pub fn within_pixels(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= MOST_PIXELS
}

/// The size a picture with too long a side is scaled down to, or `None` if it fits.
#[must_use]
pub fn shrunk(width: u32, height: u32) -> Option<(u32, u32)> {
    let longest = width.max(height);
    if longest <= LONGEST_SIDE {
        return None;
    }
    let side = |length: u32| {
        let scaled = u64::from(length) * u64::from(LONGEST_SIDE) / u64::from(longest);
        // At most `LONGEST_SIDE`, because `length` is at most `longest`.
        u32::try_from(scaled).unwrap_or(LONGEST_SIDE).max(1)
    };
    Some((side(width), side(height)))
}

/// The scale vector graphics of this own size are drawn at when `wanted` is asked for: never
/// beyond the longest side or the number of pixels.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "the limits are far below 2^23")]
pub fn drawn_scale(width: f32, height: f32, wanted: f32) -> f32 {
    let side = LONGEST_SIDE as f32 / width.max(height);
    let area = (MOST_PIXELS as f32 / (width * height)).sqrt();
    // A little less than the limit, because the sides are rounded up.
    wanted.min(side).min(area * 0.999)
}

/// Whether a JPEG goes on to its end. A cut off one decodes without an error, with its lower
/// part missing, so nothing else would say it.
#[must_use]
pub fn jpeg_is_complete(content: &[u8]) -> bool {
    // Behind the start marker.
    let mut at = 2;
    while let Some(&[first, marker]) = content.get(at..at + 2) {
        at += match (first, marker) {
            (0xff, 0xd9) => return true,
            // Picture data, or a byte that only fills.
            (first, _) if first != 0xff => 1,
            (_, 0xff) => 1,
            // Markers without a length, and a 0xff that belongs to the data.
            (_, 0x00 | 0x01 | 0xd0..=0xd8) => 2,
            // A part with a length, such as the small picture a camera puts in front.
            _ => match content.get(at + 2..at + 4) {
                Some(&[high, low]) => 2 + usize::from(u16::from_be_bytes([high, low])),
                _ => return false,
            },
        };
    }
    false
}

/// The scale that shows the whole picture in `room`. A small one is not blown up.
#[must_use]
pub fn fit_scale(picture: (f32, f32), room: (f32, f32)) -> f32 {
    (room.0 / picture.0)
        .min(room.1 / picture.1)
        .clamp(0.001, 1.)
}

/// The next zoom step above or below `percent`, if there is one.
#[must_use]
pub fn zoom_step(percent: f32, up: bool) -> Option<u16> {
    let mut steps = ZOOM_STEPS.into_iter();
    if up {
        steps.find(|&step| f32::from(step) > percent + 0.5)
    } else {
        steps.rfind(|&step| f32::from(step) < percent - 0.5)
    }
}

#[cfg(test)]
mod tests;

//! Drawing vector graphics in a second process of Sluice. The library cannot be stopped and
//! some files take minutes, so only a process of its own can be given up.
//!
//! The file goes in on standard input. Out comes the picture's own width and height as `f32`,
//! width and height of the pixels as `u32`, all little endian, and then the pixels.

use std::{
    ffi::OsString,
    io::{self, Read, Write},
    os::windows::process::CommandExt as _,
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use gpui_kit::RenderImage;
use image::{Frame, RgbaImage};
use sluice_core::{MOST_PIXELS, PictureKind, shrunk};

use super::{PictureNote, Refusal, ShownPicture, Vector, svg};

/// The argument that makes Sluice draw one picture instead of starting.
const DRAW_SVG: &str = "--draw-svg";
/// After this long the process is ended.
const MOST_WAIT: Duration = Duration::from_secs(10);
/// How often it is looked whether it is done, or no longer wanted.
const PAUSE: Duration = Duration::from_millis(10);
const HEADER: usize = 16;
/// Keeps Windows from opening a console for a debug build.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Draws for another process if the arguments ask for that, and says whether they did.
pub fn draw_svg_instead(mut arguments: impl Iterator<Item = OsString>) -> bool {
    if arguments.next().is_none_or(|first| first != DRAW_SVG) {
        return false;
    }
    let scale = arguments.next();
    let scale = scale.and_then(|scale| scale.to_str()?.parse().ok());
    if let Err(error) = serve(scale.unwrap_or(1.), io::stdin().lock(), io::stdout().lock()) {
        // The one that asked sees that nothing whole came.
        tracing::warn!(%error, "a picture was not drawn");
    }
    true
}

fn serve(scale: f32, mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut content = Vec::new();
    input.read_to_end(&mut content)?;
    let Some(drawing) = svg::draw(&content, scale) else {
        return Ok(());
    };
    for part in [drawing.width, drawing.height] {
        output.write_all(&part.to_le_bytes())?;
    }
    for part in [drawing.wide, drawing.high] {
        output.write_all(&part.to_le_bytes())?;
    }
    output.write_all(&drawing.pixels)?;
    output.flush()
}

/// Has `program` draw `content`, and ends it after ten seconds or once `stop` is set.
pub(super) fn show(
    program: &Path,
    content: Arc<Vec<u8>>,
    scale: f32,
    stop: &AtomicBool,
) -> Result<ShownPicture, Refusal> {
    let broken = Refusal::Broken(Some(PictureKind::Svg));
    let mut child = Command::new(program)
        .arg(DRAW_SVG)
        .arg(scale.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|error| Refusal::Unread(error.into()))?;
    let answer = answer(&mut child, &content, stop);
    // Ends it also where it is still busy, and takes away what is left of it.
    child.kill().ok();
    child.wait().ok();
    let answer = answer?.ok_or(Refusal::TooSlow)?;
    let Some(drawn) = read(answer) else {
        return Err(broken);
    };
    let (width, height) = (whole(drawn.width), whole(drawn.height));
    let note = shrunk(width, height).map(|_| PictureNote::ScaledDown);
    let scale = f32::from(u16::try_from(drawn.wide).unwrap_or(u16::MAX)) / drawn.width;
    Ok(ShownPicture {
        image: drawn.image,
        width,
        height,
        kind: PictureKind::Svg,
        note,
        vector: Some(Vector { content, scale }),
    })
}

/// What the process writes, or `None` if it did not end in time or is not wanted any more.
fn answer(
    child: &mut Child,
    content: &Arc<Vec<u8>>,
    stop: &AtomicBool,
) -> Result<Option<Vec<u8>>, Refusal> {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(Refusal::Broken(Some(PictureKind::Svg)));
    };
    let content = Arc::clone(content);
    // Beside this thread, so that neither pipe can hold up the clock.
    let talk = thread::spawn(move || {
        input.write_all(&content)?;
        drop(input);
        let mut answer = Vec::new();
        let most = HEADER as u64 + MOST_PIXELS * 4;
        output.take(most).read_to_end(&mut answer)?;
        io::Result::Ok(answer)
    });
    let started = Instant::now();
    while !talk.is_finished() {
        if stop.load(Ordering::Relaxed) || started.elapsed() > MOST_WAIT {
            return Ok(None);
        }
        thread::sleep(PAUSE);
    }
    match talk.join() {
        Ok(Ok(answer)) => Ok(Some(answer)),
        Ok(Err(error)) => Err(Refusal::Unread(error.into())),
        Err(_) => Err(Refusal::Broken(Some(PictureKind::Svg))),
    }
}

/// The picture out of the answer of the process.
struct Drawn {
    width: f32,
    height: f32,
    wide: u32,
    image: Arc<RenderImage>,
}

/// `None` if the answer is not whole, as after a crash or a file that cannot be read.
fn read(mut answer: Vec<u8>) -> Option<Drawn> {
    if answer.len() < HEADER {
        return None;
    }
    let pixels = answer.split_off(HEADER);
    let part = |at: usize| <[u8; 4]>::try_from(answer.get(at..at + 4)?).ok();
    let (width, height) = (f32::from_le_bytes(part(0)?), f32::from_le_bytes(part(4)?));
    let (wide, high) = (u32::from_le_bytes(part(8)?), u32::from_le_bytes(part(12)?));
    let mut buffer = RgbaImage::from_raw(wide, high, pixels)?;
    for pixel in buffer.as_chunks_mut::<4>().0 {
        unweighted_bgra(pixel);
    }
    Some(Drawn {
        width,
        height,
        wide,
        image: Arc::new(RenderImage::new(vec![Frame::new(buffer)])),
    })
}

/// GPUI reads blue first and colors that are not weighted by alpha.
fn unweighted_bgra(pixel: &mut [u8]) {
    pixel.swap(0, 2);
    let alpha = u16::from(pixel[3]);
    if alpha > 0 && alpha < 255 {
        for color in &mut pixel[..3] {
            let full = u16::from(*color) * 255 / alpha;
            *color = u8::try_from(full).unwrap_or(u8::MAX);
        }
    }
}

/// The picture's own size in whole pixels.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a size the library took is positive, and a larger one stays at the maximum"
)]
fn whole(length: f32) -> u32 {
    (length.ceil() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(content: &str) -> Option<Drawn> {
        let mut out = Vec::new();
        serve(2., content.as_bytes(), &mut out).unwrap();
        read(out)
    }

    #[test]
    fn what_the_process_writes_is_read_back() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3\" height=\"2\">\
                   <rect width=\"3\" height=\"2\" fill=\"#c80a1e\" fill-opacity=\"0.5\"/></svg>";
        let drawn = answer(svg).unwrap();
        assert!((drawn.width - 3.).abs() < f32::EPSILON);
        assert_eq!(drawn.wide, 6);
        let pixel = &drawn.image.as_bytes(0).unwrap()[..4];
        // Blue first, and the colors as they are, not weighted by the half alpha.
        assert!(pixel[0].abs_diff(30) <= 2 && pixel[2].abs_diff(200) <= 2);
        assert!(pixel[3].abs_diff(128) <= 1);
    }

    #[test]
    fn nothing_whole_comes_of_what_cannot_be_read() {
        assert!(answer("no graphics").is_none());
        assert!(read(vec![0; HEADER - 1]).is_none());
        assert!(read(vec![0xff; HEADER + 3]).is_none());
    }

    #[test]
    fn only_its_own_argument_makes_it_draw() {
        assert!(!draw_svg_instead(std::iter::empty()));
        assert!(!draw_svg_instead([OsString::from("--other")].into_iter()));
    }
}

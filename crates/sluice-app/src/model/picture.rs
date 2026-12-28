//! Getting a picture and turning it into what the preview shows.

mod decode;
mod svg;
mod svg_process;

use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool},
};

use gpui_kit::{AsyncApp, RenderImage};
use sluice_core::{MOST_SVG_BYTES, PictureKind, most_picture_bytes};
use sluice_remote::Control;

use super::difference::{Origin, Unread, content};
pub use svg_process::draw_svg_instead;

/// Why there is no picture to show.
#[derive(Debug)]
pub enum Refusal {
    /// The file is larger than the preview reads.
    FileTooLarge {
        /// How large it is.
        size: u64,
        /// How large it may be.
        most: u64,
    },
    /// The header names more pixels than are decoded.
    TooManyPixels {
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
    },
    /// A kind Sluice knows but does not draw.
    NotShown(PictureKind),
    /// Not a picture, or one that cannot be read to its end.
    Broken(Option<PictureKind>),
    /// Drawing vector graphics did not end in time.
    TooSlow,
    /// The file could not be fetched or read.
    Unread(Unread),
}

/// What is not quite as in the file, said above the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureNote {
    /// The animation is too large to hold all of it.
    FirstFrameOnly,
    /// A side was too long for the screen.
    ScaledDown,
    /// The file ends before the picture does.
    Incomplete,
}

/// Vector graphics, kept so that they can be drawn anew at another size.
#[derive(Clone)]
pub struct Vector {
    content: Arc<Vec<u8>>,
    /// Pixels per unit of the picture's own size in the image on screen.
    pub scale: f32,
}

/// A picture ready for the screen.
pub struct ShownPicture {
    /// The pixels, with one frame or more.
    pub image: Arc<RenderImage>,
    /// Width of the picture itself, which the image may be scaled from.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// What the file is.
    pub kind: PictureKind,
    /// What is not as in the file.
    pub note: Option<PictureNote>,
    /// Set for vector graphics.
    pub vector: Option<Vector>,
}

/// Which file to show.
pub struct PictureFile {
    /// Where it is read from.
    pub source: Origin,
    /// Its name, which says how large it may be.
    pub name: String,
    /// Its size as the folder lists it.
    pub size: u64,
}

/// What getting a picture needs.
pub struct PictureWork {
    /// The folder server files are fetched into.
    pub data: PathBuf,
    /// The program that draws vector graphics, which is Sluice itself.
    pub program: PathBuf,
    /// Stops a download.
    pub control: Arc<Control>,
    /// Stops drawing.
    pub stop: Arc<AtomicBool>,
    /// Pixels of the screen per unit, which vector graphics are drawn for.
    pub scale: f32,
}

impl PictureWork {
    /// Fetches and decodes `file`. A file too large by its listed size is not even fetched.
    pub async fn load(self, file: PictureFile, cx: &mut AsyncApp) -> Result<ShownPicture, Refusal> {
        let (size, most) = (file.size, most_picture_bytes(&file.name));
        let fetched = content(
            &file.source,
            Some(size),
            most,
            &self.data,
            &self.control,
            cx,
        );
        let content = fetched.await.map_err(Refusal::Unread)?;
        let content = content.ok_or(Refusal::FileTooLarge { size, most })?;
        let made = cx
            .background_executor()
            .spawn(async move { self.make(content) });
        made.await
    }

    fn make(&self, content: Vec<u8>) -> Result<ShownPicture, Refusal> {
        let kind = PictureKind::of(&content).ok_or(Refusal::Broken(None))?;
        if !kind.is_shown() {
            return Err(Refusal::NotShown(kind));
        }
        if kind != PictureKind::Svg {
            return decode::decode(kind, &content);
        }
        // Also for vector graphics that do not call themselves so.
        let size = content.len() as u64;
        if size > MOST_SVG_BYTES {
            let most = MOST_SVG_BYTES;
            return Err(Refusal::FileTooLarge { size, most });
        }
        svg_process::show(&self.program, Arc::new(content), self.scale, &self.stop)
    }
}

/// Draws vector graphics anew, `scale` pixels per unit of their own size.
pub async fn redraw(
    vector: Vector,
    scale: f32,
    program: PathBuf,
    stop: Arc<AtomicBool>,
    cx: &mut AsyncApp,
) -> Result<ShownPicture, Refusal> {
    let drawn = cx
        .background_executor()
        .spawn(async move { svg_process::show(&program, vector.content, scale, &stop) });
    drawn.await
}

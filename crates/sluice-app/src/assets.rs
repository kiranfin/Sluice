//! Icons and fonts built into the program.

use std::borrow::Cow;

use gpui_kit::{App, AssetSource, Result, SharedString};

macro_rules! embedded {
    ($folder:literal, $($name:literal),+) => {
        &[$((
            concat!($folder, "/", $name),
            include_bytes!(concat!("../assets/", $folder, "/", $name)).as_slice(),
        )),+]
    };
}

const ICONS: &[(&str, &[u8])] = embedded!(
    "icons",
    "check.svg",
    "close.svg",
    "code.svg",
    "config.svg",
    "down.svg",
    "folder.svg",
    "image.svg",
    "logo.svg",
    "maximize.svg",
    "minimize.svg",
    "plus.svg",
    "text.svg",
    "up.svg"
);

const FONTS: &[(&str, &[u8])] = embedded!(
    "fonts",
    "Figtree-Medium.ttf",
    "Figtree-Regular.ttf",
    "Figtree-SemiBold.ttf",
    "Geist-Medium.ttf",
    "Geist-Regular.ttf",
    "Geist-SemiBold.ttf",
    "GeistMono-Medium.ttf",
    "GeistMono-Regular.ttf",
    "GeistMono-SemiBold.ttf"
);

/// Sluice's own icons, then whatever the UI kit ships.
pub(crate) struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match ICONS.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

/// Registers the bundled fonts. Without them Windows substitutes its own.
pub(crate) fn load_fonts(cx: &App) {
    let fonts = FONTS.iter().map(|(_, bytes)| Cow::Borrowed(*bytes));
    if let Err(error) = cx.text_system().add_fonts(fonts.collect()) {
        tracing::error!(%error, "bundled fonts could not be loaded");
    }
}

//! Icons, images and fonts built into the program.

use std::borrow::Cow;

use gpui_kit::{App, AssetSource, Result, SharedString, assets::icon_assets};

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
    "ask.svg",
    "back.svg",
    "box.svg",
    "cart.svg",
    "check.svg",
    "close.svg",
    "cloud.svg",
    "code.svg",
    "compare.svg",
    "collapse.svg",
    "config.svg",
    "copy.svg",
    "database.svg",
    "diff.svg",
    "dock-bottom.svg",
    "dock-left.svg",
    "dock-right.svg",
    "down.svg",
    "download.svg",
    "edit.svg",
    "expand.svg",
    "fold.svg",
    "find.svg",
    "folder.svg",
    "forward.svg",
    "globe.svg",
    "home.svg",
    "image.svg",
    "lock.svg",
    "logo-back.svg",
    "logo-out.svg",
    "maximize.svg",
    "minimize.svg",
    "new-folder.svg",
    "parent.svg",
    "pc.svg",
    "plus.svg",
    "pop-out.svg",
    "redo.svg",
    "rename.svg",
    "retry.svg",
    "server.svg",
    "star-on.svg",
    "star.svg",
    "term.svg",
    "text.svg",
    "transfers.svg",
    "trash.svg",
    "undo.svg",
    "up.svg",
    "upload-all.svg",
    "upload.svg",
    "warn.svg",
    "wrap.svg"
);

// The pictures a server can have besides our own, taken from the set the UI kit comes with.
icon_assets!(
    ServerIcons,
    [
        HardDrive,
        Cpu,
        Network,
        Router,
        Wifi,
        Laptop,
        Smartphone,
        Printer,
        Mail,
        MessageCircle,
        Rss,
        Link,
        Lock,
        Key,
        Shield,
        GitBranch,
        Bug,
        Braces,
        Box,
        Package,
        Container,
        Bot,
        FlaskConical,
        Wrench,
        Settings,
        Store,
        Building2,
        Briefcase,
        CreditCard,
        ChartColumn,
        Users,
        GraduationCap,
        BookOpen,
        Newspaper,
        Camera,
        Music,
        Film,
        Gamepad2,
        Palette,
        Heart,
        Flag,
        Zap,
        Flame,
        Rocket,
        Leaf,
        Coffee,
        Gem,
        Crown,
        PawPrint
    ]
);

const IMAGES: &[(&str, &[u8])] = embedded!("images", "color-wheel.png");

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

/// Sluice's own icons and images, the server icons, then whatever the UI kit ships.
pub(crate) struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let mut own = ICONS.iter().chain(IMAGES);
        match own.find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => match ServerIcons.load(path)? {
                Some(bytes) => Ok(Some(bytes)),
                None => gpui_kit::assets::Assets.load(path),
            },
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

#[cfg(test)]
mod tests {
    use sluice_core::ServerIcon;

    use super::*;
    use crate::components::server_icon_file;

    const APP_ICON: &[u8] = include_bytes!("../assets/app-icon/sluice.ico");

    #[test]
    fn the_app_icon_has_every_size_windows_asks_for() {
        let count = usize::from(u16::from_le_bytes([APP_ICON[4], APP_ICON[5]]));
        // After the header one entry of 16 bytes per picture, its first byte the width.
        let sizes: Vec<u16> = APP_ICON[6..]
            .chunks(16)
            .take(count)
            .map(|entry| match entry[0] {
                0 => 256,
                width => u16::from(width),
            })
            .collect();

        assert_eq!(sizes, [16, 20, 24, 32, 40, 48, 64, 256]);
    }

    #[test]
    fn every_server_icon_is_built_in() {
        for picture in ServerIcon::ALL {
            let name = format!("icons/{}.svg", server_icon_file(picture));

            let found = Assets.load(&name);

            assert!(found.is_ok_and(|found| found.is_some()), "{name}");
        }
    }

    #[test]
    fn both_layers_of_the_logo_are_built_in() {
        for name in ["icons/logo-out.svg", "icons/logo-back.svg"] {
            let found = Assets.load(name);

            assert!(found.is_ok_and(|found| found.is_some()), "{name}");
        }
    }
}

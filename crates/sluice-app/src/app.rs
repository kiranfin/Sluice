//! Application start: log, fonts, theme and the main window.

use std::{fs, io, path::Path, sync::Mutex};

use gpui_kit::{App, AppContext as _, Bounds, TitlebarOptions, WindowOptions, px, size};
use sluice_core::Appearance;

use crate::{assets, model::Catalog, services, strings, theme, views::Shell, window_place};

/// What Windows knows Sluice by, for its messages and the taskbar. The installer gives its
/// shortcuts the same one.
const APP_ID: &str = "kiranfin.Sluice";
/// Window size on first start.
const DEFAULT_SIZE: (f32, f32) = (1440., 900.);
/// Smallest size the layout is designed for.
const MINIMUM_SIZE: (f32, f32) = (1100., 760.);
/// From this size on a log is put aside at the next start, so that it cannot fill the disk.
const LOG_LIMIT: u64 = 5 * 1024 * 1024;

/// Keeps one older log beside the new one. Another instance that is running goes on writing
/// into the file under its new name.
fn put_large_log_aside(folder: &Path) -> io::Result<()> {
    let log = folder.join("sluice.log");
    if !fs::metadata(&log).is_ok_and(|file| file.len() > LOG_LIMIT) {
        return Ok(());
    }
    fs::rename(&log, folder.join("sluice.old.log"))
}

/// Writes to `logs/sluice.log` in the data folder, or to the console if that fails.
fn start_log() {
    let folder = services::data_folder().join("logs");
    let mut kept = Ok(());
    let file = fs::create_dir_all(&folder).and_then(|()| {
        kept = put_large_log_aside(&folder);
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join("sluice.log"))
    });
    match file {
        Ok(file) => tracing_subscriber::fmt()
            // Never below info: the FTP library writes the password at trace level.
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .init(),
        Err(error) => {
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::INFO)
                .with_writer(io::stderr)
                .init();
            tracing::warn!(%error, "no log file");
        }
    }
    // Only now there is somewhere to say it.
    if let Err(error) = kept {
        tracing::warn!(%error, "the large log stays");
    }
}

/// Runs the app until its main window is closed.
pub fn run() {
    // A second process of Sluice that only draws one picture, and ends.
    if crate::model::draw_svg_instead(std::env::args_os().skip(1)) {
        return;
    }
    start_log();
    let services = match services::Services::system() {
        Ok(services) => services,
        Err(error) => {
            tracing::error!(%error, "the network cannot be started");
            return;
        }
    };
    let updates = services.updates.clone();
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            open_main_window(services, cx);
            cx.activate(true);
        });
    // Only now nothing of Sluice is open, and its program file can be replaced.
    updates.start_pending();
}

/// Prepares the UI toolkit, the bundled fonts and the default theme.
pub fn init(cx: &mut App) {
    // Before any window, and without it Windows shows no message.
    cx.set_app_identity(APP_ID, strings::APP_NAME);
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    let look = Appearance::default();
    let colors = theme::Palette::load(&look.scheme, look.accent);
    theme::apply(look, colors, cx);
}

fn open_main_window(services: services::Services, cx: &mut App) {
    let saved = Catalog::saved_window(&services.store);
    let fallback = Bounds::centered(None, size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1)), cx);
    let screens: Vec<_> = cx
        .displays()
        .iter()
        .map(|screen| (screen.id(), screen.bounds()))
        .collect();
    let (display_id, bounds) = window_place::opening(saved, &screens, fallback);
    let options = WindowOptions {
        window_bounds: Some(bounds),
        display_id,
        window_min_size: Some(size(px(MINIMUM_SIZE.0), px(MINIMUM_SIZE.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            // Sluice draws its own title bar.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..WindowOptions::default()
    };
    gpui_kit::open_window(options, cx, |window, cx| {
        // Terminals can have windows of their own, which close without ending the app.
        let main = window.window_handle().window_id();
        cx.on_window_closed(move |cx, closed| {
            if closed == main {
                cx.quit();
            }
        })
        .detach();
        cx.new(|cx| Shell::new(services, window, cx))
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_log_is_put_aside_and_replaces_the_one_before() {
        let folder = std::env::temp_dir().join(format!("sluice-log-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (log, old) = (folder.join("sluice.log"), folder.join("sluice.old.log"));

        fs::write(&log, "small").unwrap();
        put_large_log_aside(&folder).unwrap();
        assert!(log.exists() && !old.exists());

        fs::write(&old, "from before").unwrap();
        fs::File::create(&log)
            .unwrap()
            .set_len(LOG_LIMIT + 1)
            .unwrap();
        put_large_log_aside(&folder).unwrap();
        assert!(!log.exists());
        assert_eq!(fs::metadata(&old).unwrap().len(), LOG_LIMIT + 1);

        fs::remove_dir_all(&folder).unwrap();
    }
}

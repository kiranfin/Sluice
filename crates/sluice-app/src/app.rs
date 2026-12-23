//! Application start: log, fonts, theme and the main window.

use std::{fs, sync::Mutex};

use gpui_kit::{
    App, AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use sluice_core::Appearance;

use crate::{assets, services, strings, theme, views::Shell};

/// Window size on first start.
const DEFAULT_SIZE: (f32, f32) = (1440., 900.);
/// Smallest size the layout is designed for.
const MINIMUM_SIZE: (f32, f32) = (1100., 760.);

/// Writes to `logs/sluice.log` in the data folder, or to the console if that fails.
fn start_log() {
    let folder = services::data_folder().join("logs");
    let file = fs::create_dir_all(&folder).and_then(|()| {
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
                .with_writer(std::io::stderr)
                .init();
            tracing::warn!(%error, "no log file");
        }
    }
}

/// Runs the app until its main window is closed.
pub fn run() {
    start_log();
    let services = match services::Services::system() {
        Ok(services) => services,
        Err(error) => {
            tracing::error!(%error, "the network cannot be started");
            return;
        }
    };
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            open_main_window(services, cx);
            cx.activate(true);
        });
}

/// Prepares the UI toolkit, the bundled fonts and the default theme.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    let look = Appearance::default();
    let colors = theme::Palette::load(&look.scheme, look.accent);
    theme::apply(look, colors, cx);
}

fn open_main_window(services: services::Services, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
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

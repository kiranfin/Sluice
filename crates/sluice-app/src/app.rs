//! Application start: fonts, theme and the main window.

use gpui_kit::{
    App, AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use sluice_core::Appearance;

use crate::{assets, strings, theme, views::showcase::Showcase};

/// Window size on first start.
const DEFAULT_SIZE: (f32, f32) = (1440., 900.);
/// Smallest size the layout is designed for.
const MINIMUM_SIZE: (f32, f32) = (1100., 760.);

/// Runs the app until its window is closed.
pub fn run() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            open_main_window(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}

/// Prepares the UI toolkit, the bundled fonts and the default theme.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    theme::apply(Appearance::default(), cx);
}

fn open_main_window(cx: &mut App) {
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
    gpui_kit::open_window(options, cx, |_, cx| cx.new(Showcase::new)).detach();
}

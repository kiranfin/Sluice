//! Keeps the main window where the user left it.

use gpui_kit::{
    App, Bounds, Pixels, Size, Window, WindowBounds, WindowVisibility, point, px, size,
};
use sluice_core::WindowPlace;

/// What to remember of `window`.
pub(crate) fn of(window: &Window, cx: &App) -> WindowPlace {
    let (bounds, shown_maximized) = match window.window_bounds() {
        WindowBounds::Windowed(bounds) => (bounds, false),
        WindowBounds::Maximized(bounds) | WindowBounds::Fullscreen(bounds) => (bounds, true),
    };
    // Minimized, Windows no longer says that the window was maximized. What was drawn last
    // still does.
    let maximized = shown_maximized
        || window.visibility() == WindowVisibility::Hidden
            && window
                .display(cx)
                .is_some_and(|screen| fills(window.viewport_size(), screen.visible_bounds().size));
    // Screens are far smaller than these numbers, and a cast from a float stops at the ends.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    WindowPlace {
        x: f32::from(bounds.origin.x).round() as i16,
        y: f32::from(bounds.origin.y).round() as i16,
        width: f32::from(bounds.size.width).round() as u16,
        height: f32::from(bounds.size.height).round() as u16,
        maximized,
    }
}

/// Whether a window with this content took up all of `room`, give or take a rounded pixel.
fn fills(content: Size<Pixels>, room: Size<Pixels>) -> bool {
    content.width + px(2.) >= room.width && content.height + px(2.) >= room.height
}

/// The screen and the bounds to open with. A place on a screen that is gone gives way to
/// `fallback`, so that the window cannot open out of sight; it stays maximized.
pub(crate) fn opening<S: Copy>(
    saved: Option<WindowPlace>,
    screens: &[(S, Bounds<Pixels>)],
    fallback: Bounds<Pixels>,
) -> (Option<S>, WindowBounds) {
    let Some(place) = saved else {
        return (None, WindowBounds::Windowed(fallback));
    };
    let bounds = Bounds::new(
        point(px(place.x.into()), px(place.y.into())),
        size(px(place.width.into()), px(place.height.into())),
    );
    let on = screens
        .iter()
        .find(|(_, screen)| screen.contains(&bounds.center()));
    let (screen, bounds) = match on {
        Some((screen, _)) => (Some(*screen), bounds),
        None => (None, fallback),
    };
    if place.maximized {
        (screen, WindowBounds::Maximized(bounds))
    } else {
        (screen, WindowBounds::Windowed(bounds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    fn screens() -> [(u8, Bounds<Pixels>); 2] {
        [
            (1, area(0., 0., 1920., 1080.)),
            (2, area(1920., 0., 2560., 1440.)),
        ]
    }

    fn place(x: i16, maximized: bool) -> WindowPlace {
        WindowPlace {
            x,
            y: 40,
            width: 1300,
            height: 800,
            maximized,
        }
    }

    #[test]
    fn only_content_as_large_as_the_screen_counts_as_maximized() {
        let room = size(px(1920.), px(1040.));

        assert!(fills(size(px(1920.), px(1039.)), room));
        assert!(!fills(size(px(960.), px(1040.)), room), "half a screen");
        assert!(!fills(size(px(1440.), px(900.)), room));
    }

    #[test]
    fn without_a_saved_place_the_window_opens_as_on_first_start() {
        let fallback = area(240., 90., 1440., 900.);

        let opened = opening(None, &screens(), fallback);

        assert_eq!(opened, (None, WindowBounds::Windowed(fallback)));
    }

    #[test]
    fn a_saved_place_comes_back_on_its_screen_maximized_or_not() {
        let fallback = area(240., 90., 1440., 900.);
        let bounds = area(2100., 40., 1300., 800.);

        let windowed = opening(Some(place(2100, false)), &screens(), fallback);
        let maximized = opening(Some(place(2100, true)), &screens(), fallback);

        assert_eq!(windowed, (Some(2), WindowBounds::Windowed(bounds)));
        assert_eq!(maximized, (Some(2), WindowBounds::Maximized(bounds)));
    }

    #[test]
    fn a_place_on_a_screen_that_is_gone_is_not_used() {
        let fallback = area(240., 90., 1440., 900.);

        let opened = opening(Some(place(6000, true)), &screens(), fallback);

        assert_eq!(opened, (None, WindowBounds::Maximized(fallback)));
    }
}

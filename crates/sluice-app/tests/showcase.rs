//! Clicks through the showcase in a headless window.

use gpui_kit::{TestAppContext, test::TestWindowExt as _};
use sluice_app::{app, theme, views::showcase::Showcase};
use sluice_core::ColorScheme;

#[gpui_kit::test]
fn picking_a_scheme_switches_the_app(cx: &mut TestAppContext) {
    cx.update(app::init);
    let (_, cx) = cx.add_window_view(|_, cx| Showcase::new(cx));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("Bausteine", cx);
        window.click(("scheme", 2_usize), cx);
        assert_eq!(theme::current(cx).appearance.scheme, ColorScheme::Hell);
    });
}

#[gpui_kit::test]
fn selecting_a_local_file_offers_to_upload_it(cx: &mut TestAppContext) {
    cx.update(app::init);
    let (_, cx) = cx.add_window_view(|_, cx| Showcase::new(cx));
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("transfer").is_none());
        window.click(("local-files", 3_usize), cx);
        assert!(window.try_find("transfer").is_some());
    });
}

#[gpui_kit::test]
fn a_long_list_only_builds_the_rows_on_screen(cx: &mut TestAppContext) {
    cx.update(app::init);
    let (view, cx) = cx.add_window_view(|_, cx| Showcase::new(cx));
    let far_away = ("local-files", 5_000_usize);
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(view.read(cx).local_rows(), 10_000);
        assert!(window.try_find(far_away).is_none());
        view.update(cx, |showcase, cx| showcase.scroll_local_to(5_000, cx));
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find(far_away).is_some());
    });
}

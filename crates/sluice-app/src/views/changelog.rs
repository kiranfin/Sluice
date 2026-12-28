//! What changed in every version, newest first. The text is the one of `CHANGELOG.md`, so it
//! is English in either language.

use gpui_kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, Styled as _, Window, base::TestSupportExt as _, div,
    point, px,
};
use sluice_core::{VersionNotes, versions_noted};

use crate::{
    components::{
        ActionButton, ButtonKind, Dialog, GUTTER, Scrolled, release_notes, version_heading,
    },
    strings,
};

/// The file as it was when this Sluice was built.
const CHANGELOG: &str = include_str!("../../../../CHANGELOG.md");
const WIDTH: f32 = 620.;
/// The list keeps its height, so that it can be moved with the keyboard.
const HEIGHT: f32 = 460.;
/// How far an arrow key moves.
const LINE: f32 = 40.;

/// The changelog dialog of the window.
pub(crate) struct Changelog {
    open: bool,
    versions: Vec<VersionNotes>,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
    scroll: ScrollHandle,
}

impl Changelog {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            versions: versions_noted(CHANGELOG),
            focus: cx.focus_handle(),
            back: None,
            scroll: ScrollHandle::new(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            return;
        }
        self.open = true;
        self.back = window.focused(cx);
        self.scroll.set_offset(point(px(0.), px(0.)));
        let focus = self.focus.clone();
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    /// Moves the list with the keys, which a list without rows would not do by itself.
    fn move_by_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let page = HEIGHT - LINE;
        let end = self.scroll.max_offset().y;
        let now = self.scroll.offset();
        let y = match key {
            "up" => now.y + px(LINE),
            "down" => now.y - px(LINE),
            "pageup" => now.y + px(page),
            "pagedown" => now.y - px(page),
            "home" => px(0.),
            "end" => -end,
            _ => return false,
        };
        self.scroll.set_offset(point(now.x, y.clamp(-end, px(0.))));
        cx.notify();
        true
    }

    fn list(&self, cx: &App) -> AnyElement {
        let current = env!("CARGO_PKG_VERSION");
        let versions = self.versions.iter().enumerate().map(|(index, noted)| {
            let installed = (noted.version == current).then(|| strings::INSTALLED_VERSION.into());
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(version_heading(&noted.version, installed, cx))
                .child(release_notes(
                    format!("changelog-{index}"),
                    &noted.notes,
                    cx,
                ))
        });
        let text = div()
            .id("changelog-text")
            .flex()
            .flex_col()
            .gap(px(18.))
            .children(versions)
            .test_support();
        let column = div().pr(px(GUTTER)).flex().flex_col().child(text);
        div()
            .id("changelog-list")
            .h(px(HEIGHT))
            .flex()
            .flex_col()
            .child(
                Scrolled::tracked("changelog-scroll", column, &self.scroll)
                    .flex_1()
                    .min_h_0(),
            )
            .test_support()
            .into_any_element()
    }

    fn dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let close = ActionButton::new("changelog-close", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        Dialog::new(strings::CHANGELOG, &self.focus, move |window, cx| {
            view.update(cx, |this, cx| this.close(window, cx));
        })
        .width(WIDTH)
        .child(self.list(cx))
        .buttons([close])
        .into_any_element()
    }
}

impl Render for Changelog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.open.then(|| self.dialog(cx));
        div()
            .absolute()
            .inset_0()
            .capture_key_down(cx.listener(|this, event: &gpui_kit::KeyDownEvent, _, cx| {
                if this.open && this.move_by_key(&event.keystroke.key, cx) {
                    cx.stop_propagation();
                }
            }))
            .children(dialog)
    }
}

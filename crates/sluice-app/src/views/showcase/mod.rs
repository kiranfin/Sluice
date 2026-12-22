//! The showcase of milestone 0: every building block with sample data, nothing connected yet.

mod files;
mod gallery;
mod sample;
mod sidebar;

use std::rc::Rc;

use gpui_kit::{
    Context, FontFeatures, IntoElement, ParentElement as _, Render, Styled as _,
    UniformListScrollHandle, Window, div, px, relative,
};
use sluice_core::Appearance;

use crate::{
    components::{FileEntry, window_header},
    theme,
};

/// Which part of the showcase is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The two column file view.
    Files,
    /// All building blocks and the look settings.
    Gallery,
}

/// Which of the two file lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Local,
    Remote,
}

/// Root view of the showcase.
pub struct Showcase {
    page: Page,
    local: Rc<Vec<FileEntry>>,
    remote: Rc<Vec<FileEntry>>,
    selected: Option<(Side, usize)>,
    transfers_open: bool,
    local_scroll: UniformListScrollHandle,
    remote_scroll: UniformListScrollHandle,
}

impl Showcase {
    /// The showcase with its sample data, on the file page.
    #[must_use]
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            page: Page::Files,
            local: Rc::new(sample::local_files()),
            remote: Rc::new(sample::remote_files()),
            selected: None,
            transfers_open: false,
            local_scroll: UniformListScrollHandle::new(),
            remote_scroll: UniformListScrollHandle::new(),
        }
    }

    /// Scrolls the local list, so that a benchmark can move through all rows.
    pub fn scroll_local_to(&mut self, row: usize, cx: &mut Context<Self>) {
        self.local_scroll
            .scroll_to_item_strict(row, gpui_kit::ScrollStrategy::Top);
        cx.notify();
    }

    /// Number of rows in the local list.
    #[must_use]
    pub fn local_rows(&self) -> usize {
        self.local.len()
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }
}

/// Applies one changed look setting and redraws.
fn change_look(change: impl FnOnce(&mut Appearance), cx: &mut Context<Showcase>) {
    let mut appearance = theme::current(cx).appearance;
    change(&mut appearance);
    theme::apply(appearance, cx);
    cx.notify();
}

impl Render for Showcase {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx);
        let (bg, text) = (theme.colors.bg, theme.colors.text);
        let family = theme.appearance.typeface.family();
        let (title, actions) = match self.page {
            Page::Files => files::header(self, cx),
            Page::Gallery => gallery::header(),
        };
        let header = window_header(title, actions, cx);
        let content = match self.page {
            Page::Files => files::render(self, cx),
            Page::Gallery => gallery::render(self, cx),
        };
        div()
            .relative()
            .size_full()
            .flex()
            .bg(bg)
            .text_color(text)
            .font_family(family)
            .text_size(px(14.))
            .line_height(relative(1.4))
            .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
            .child(sidebar::render(self.page, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .pt(px(18.))
                    .pb(px(18.))
                    .pl(px(6.))
                    .pr(px(18.))
                    .child(header)
                    .child(content),
            )
            .children((self.page == Page::Files && self.transfers_open).then(|| {
                div()
                    .absolute()
                    .top(px(70.))
                    .right(px(18.))
                    .child(files::transfers(cx))
            }))
    }
}

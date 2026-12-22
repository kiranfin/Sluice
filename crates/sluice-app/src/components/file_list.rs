//! A file list that only builds the rows on screen, and its rows.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, UniformListScrollHandle, Window,
    base::Button, div, prelude::FluentBuilder as _, px, relative, uniform_list,
};
use sluice_core::FileKind;

use super::{Status, file_tile, status_tag};
use crate::theme;

/// What a row shows about one file or folder, already formatted.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// File name.
    pub name: SharedString,
    /// Decides the tile.
    pub kind: FileKind,
    /// Size, or number of entries of a folder.
    pub size: SharedString,
    /// Last change.
    pub date: SharedString,
    /// Shown in place of the date.
    pub status: Option<Status>,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One line of a file list.
#[derive(IntoElement)]
pub struct FileRow {
    id: ElementId,
    entry: FileEntry,
    selected: bool,
    on_click: ClickHandler,
}

impl FileRow {
    /// A row for `entry`.
    pub fn new(
        id: impl Into<ElementId>,
        entry: FileEntry,
        selected: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            entry,
            selected,
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = theme.colors.clone();
        let height = f32::from(theme.appearance.density.row_height());
        let tile = file_tile(self.entry.kind, cx);
        let detail = match self.entry.status {
            Some(status) => status_tag(status, cx).into_any_element(),
            None => div().truncate().child(self.entry.date).into_any_element(),
        };
        let name = div()
            .w(relative(0.5))
            .flex()
            .items_center()
            .gap(px(12.))
            .text_color(c.text)
            .child(tile)
            .child(div().truncate().child(self.entry.name.clone()));

        Button::new(self.id)
            .accessibility_label(self.entry.name)
            .selected(self.selected)
            .w_full()
            .h(px(height))
            .justify_start()
            .pl(px(10.))
            .pr(px(12.))
            .rounded(px(11.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(if self.selected { c.text } else { c.muted })
            .map(|this| {
                if self.selected {
                    this.bg(c.selection)
                } else {
                    this.hover(move |style| style.bg(c.raised))
                }
            })
            .on_click(self.on_click)
            .child(name)
            .child(div().w(relative(0.26)).flex().px(px(6.)).child(detail))
            .child(
                div()
                    .w(relative(0.24))
                    .flex()
                    .justify_end()
                    .child(self.entry.size),
            )
    }
}

/// Empty rows after the last one, so that the floating action bar never covers it for good.
const SPACER_ROWS: usize = 2;

/// A scrolling list of `count` rows. `rows` is asked for the visible range only.
pub fn file_list(
    id: &'static str,
    count: usize,
    scroll: &UniformListScrollHandle,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<FileRow> + 'static,
) -> AnyElement {
    let elements = move |range: Range<usize>, window: &mut Window, cx: &mut App| {
        let files = range.start.min(count)..range.end.min(count);
        let spacers = range.len() - files.len();
        let height = f32::from(theme::current(cx).appearance.density.row_height());
        let spacer = move |_| div().h(px(height)).into_any_element();
        rows(files, window, cx)
            .into_iter()
            .map(IntoElement::into_any_element)
            .chain((0..spacers).map(spacer))
            .collect::<Vec<_>>()
    };
    uniform_list(id, count + SPACER_ROWS, elements)
        .track_scroll(scroll)
        .size_full()
        .into_any_element()
}

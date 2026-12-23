//! A file list that only builds the rows on screen, and its rows.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, Point, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, UniformListScrollHandle, Window, base::Button,
    div, prelude::FluentBuilder as _, px, uniform_list,
};
use sluice_core::FileKind;

use super::{
    DragChip, DropTarget, Status,
    column_header::{CELL_PADDING, DATE_WIDTH, SIZE_WIDTH, STATUS_WIDTH},
    file_icon, status_text,
};
use crate::theme;

/// What a row shows about one file or folder, already formatted.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// File name.
    pub name: SharedString,
    /// Decides the icon.
    pub kind: FileKind,
    /// Size; empty for folders.
    pub size: SharedString,
    /// Last change.
    pub date: SharedString,
    /// How it differs from the server, if the list has that column.
    pub status: Option<Status>,
    /// Normally hidden, and therefore dimmed.
    pub hidden: bool,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Adds dragging or dropping to the button of a row.
type Extra = Box<dyn FnOnce(Button, &App) -> Button>;

/// One line of a file list.
#[derive(IntoElement)]
pub struct FileRow {
    id: ElementId,
    entry: FileEntry,
    selected: bool,
    with_status: bool,
    on_click: ClickHandler,
    extras: Vec<Extra>,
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
            with_status: false,
            on_click: Box::new(on_click),
            extras: Vec::new(),
        }
    }

    /// Adds the column that tells how the file differs from the server.
    #[must_use]
    pub fn with_status(mut self, with_status: bool) -> Self {
        self.with_status = with_status;
        self
    }

    /// Called with the pointer's position when the right button goes down.
    #[must_use]
    pub fn on_menu(
        mut self,
        handler: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.extras.push(Box::new(move |row: Button, _: &App| {
            row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                handler(event.position, window, cx);
            })
        }));
        self
    }

    /// The row can be dragged; `value` arrives where it is let go.
    #[must_use]
    pub fn draggable<T: Clone + 'static>(mut self, value: T, chip: SharedString) -> Self {
        self.extras.push(Box::new(move |row: Button, _: &App| {
            row.on_drag(value, move |_, grab, _, cx| {
                cx.new(|_| DragChip::new(chip.clone(), grab))
            })
        }));
        self
    }

    /// Things can be let go over the row, as for a folder.
    #[must_use]
    pub fn droppable<T: 'static>(mut self, target: DropTarget<T>) -> Self {
        self.extras
            .push(Box::new(move |row, cx| target.attach(row, cx)));
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = theme.colors.clone();
        let height = f32::from(theme.appearance.density.row_height());
        let cell = |width: f32| div().w(px(width)).flex_shrink_0().px(px(CELL_PADDING));
        let name = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(CELL_PADDING - 1.))
            .text_color(c.text)
            .child(file_icon(self.entry.kind, cx))
            .child(div().min_w_0().truncate().child(self.entry.name.clone()));
        let size = cell(SIZE_WIDTH).flex().justify_end().child(self.entry.size);
        let date = cell(DATE_WIDTH).truncate().child(self.entry.date);
        let status = self.with_status.then(|| {
            cell(STATUS_WIDTH).children(self.entry.status.map(|status| status_text(status, cx)))
        });

        let button = Button::new(self.id);
        let button = self
            .extras
            .into_iter()
            .fold(button, |row, extra| extra(row, cx));
        button
            .accessibility_label(self.entry.name)
            .selected(self.selected)
            .w_full()
            .h(px(height))
            .justify_start()
            // Room for letters that reach below the line, which cut text would lose.
            .line_height(px(18.))
            .rounded(px(6.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(if self.selected { c.text } else { c.muted })
            .when(self.entry.hidden, |this| this.opacity(0.6))
            .map(|this| {
                if self.selected {
                    this.bg(c.selection)
                } else {
                    this.hover(move |style| style.bg(c.control))
                }
            })
            .on_click(self.on_click)
            .child(name)
            .child(size)
            .child(date)
            .children(status)
    }
}

/// A scrolling list of `count` rows. `rows` is asked for the visible range only.
pub fn file_list(
    id: &'static str,
    count: usize,
    scroll: &UniformListScrollHandle,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<FileRow> + 'static,
) -> AnyElement {
    uniform_list(id, count, rows)
        .track_scroll(scroll)
        .size_full()
        .into_any_element()
}

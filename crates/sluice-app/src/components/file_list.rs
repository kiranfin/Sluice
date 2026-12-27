//! A file list that only builds the rows on screen, and its rows. A row can also hold a
//! field, while its name is typed.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Div, ElementId, Entity, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, Point, RenderOnce, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Svg, UniformListScrollHandle, Window,
    base::Button, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px, uniform_list,
};
use sluice_core::{ColumnWidths, FileKind, SortKey};

use super::{
    DragChip, DropTarget, FieldState, Scrolled, Status,
    column_header::{CELL_PADDING, column_box},
    file_icon,
    file_name::{CancelHandler, marked_name, name_cell, name_field},
    status_text,
};
use crate::theme;

/// What a row shows about one file or folder, already formatted.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// File name.
    pub name: SharedString,
    /// Parts of the name a filter found, as ranges of bytes.
    pub marked: Vec<Range<usize>>,
    /// Decides the icon.
    pub kind: FileKind,
    /// Size; empty for folders.
    pub size: SharedString,
    /// Last change.
    pub date: SharedString,
    /// How it differs from the server, if the list has that column.
    pub status: Option<Status>,
    /// Something going on with it, said behind the name.
    pub note: Option<SharedString>,
    /// Normally hidden, and therefore dimmed.
    pub hidden: bool,
}

/// What makes the icon and name of a row something to drag.
type Handle = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// The label that follows the pointer, saying `chip`.
fn chip_of<T>(
    chip: SharedString,
) -> impl Fn(&T, Point<Pixels>, &mut Window, &mut App) -> Entity<DragChip> + 'static {
    move |_, grab, _, cx| {
        let chip = DragChip::new(chip.clone(), grab, cx);
        cx.new(|_| chip)
    }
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
    /// Where the keys are in the list.
    cursor: bool,
    with_status: bool,
    widths: ColumnWidths,
    on_click: ClickHandler,
    extras: Vec<Extra>,
    /// The field that takes the place of the name, and what Escape does.
    editing: Option<(Entity<FieldState>, CancelHandler)>,
    handle: Option<Handle>,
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
            cursor: false,
            with_status: false,
            widths: ColumnWidths::default(),
            on_click: Box::new(on_click),
            extras: Vec::new(),
            editing: None,
            handle: None,
        }
    }

    /// Replaces the name with `field`. The row then only takes what is typed; `on_cancel`
    /// is called for Escape.
    #[must_use]
    pub fn editing(
        mut self,
        field: &Entity<FieldState>,
        on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.editing = Some((field.clone(), Box::new(on_cancel)));
        self
    }

    /// Rings the row the keys are on, which may not be selected.
    #[must_use]
    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }

    /// Adds the column that tells how the file differs from the server.
    #[must_use]
    pub fn with_status(mut self, with_status: bool) -> Self {
        self.with_status = with_status;
        self
    }

    /// The widths of the columns, as the header above has them.
    #[must_use]
    pub fn widths(mut self, widths: ColumnWidths) -> Self {
        self.widths = widths;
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

    /// The row can be dragged; `value` arrives where it is let go. It is taken `anywhere`,
    /// as a selected row is, or only by its icon and name, so that the rest of it marks.
    #[must_use]
    pub fn draggable<T: Clone + 'static>(
        mut self,
        value: T,
        chip: SharedString,
        anywhere: bool,
    ) -> Self {
        if anywhere {
            self.extras.push(Box::new(move |row: Button, _: &App| {
                row.on_drag(value, chip_of(chip))
            }));
        } else {
            self.handle = Some(Box::new(move |handle| handle.on_drag(value, chip_of(chip))));
        }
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
        let name = name_cell(cx);
        let icon = file_icon(self.entry.kind, cx);
        let cells = self.cells(cx);
        if let Some((field, on_cancel)) = self.editing {
            let name = name.child(icon).child(name_field(&field, on_cancel, cx));
            return editing_row(self.id, height, name, cells, cx);
        }
        let handle = handle(&self.id, &self.entry, self.handle, icon, cx);
        let name = name.h_full().child(handle);
        let button = Button::new(self.id);
        let button = self
            .extras
            .into_iter()
            .fold(button, |row, extra| extra(row, cx));
        let ring = if self.cursor {
            c.accent.into()
        } else {
            gpui_kit::transparent_black()
        };
        button
            // The list is one stop of the keyboard, not one for every row.
            .focusable(false)
            .accessibility_label(self.entry.name)
            .selected(self.selected)
            .w_full()
            .h(px(height))
            .justify_start()
            .overflow_hidden()
            // Room for letters that reach below the line, which cut text would lose.
            .line_height(px(18.))
            .rounded(px(6.))
            .border_1()
            .border_color(ring)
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
            .children(cells)
            .into_any_element()
    }
}

/// The icon and name of a row, which a row that is not selected is carried by. It is only
/// as wide as what it says: the room beside it belongs to the row.
fn handle(
    row: &ElementId,
    entry: &FileEntry,
    carried: Option<Handle>,
    icon: Svg,
    cx: &App,
) -> impl IntoElement + use<> {
    let ok = theme::current(cx).colors.ok;
    let text = marked_name(entry.name.clone(), entry.marked.clone(), cx);
    let note = entry.note.clone();
    let handle = div()
        .id(ElementId::from((row.clone(), "name")))
        .h_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon)
        .child(div().min_w_0().truncate().child(text))
        .children(note.map(|note| div().flex_shrink_0().text_color(ok).child(note)));
    match carried {
        Some(carried) => carried(handle),
        None => handle,
    }
    .test_support()
}

/// A row whose name is being typed, which is no button.
fn editing_row(id: ElementId, height: f32, name: Div, cells: Vec<Div>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .id(id)
        .w_full()
        .h(px(height))
        .flex()
        .items_center()
        .overflow_hidden()
        .line_height(px(18.))
        .rounded(px(6.))
        .bg(c.selection)
        .text_color(c.text)
        .child(name)
        .children(cells)
        .into_any_element()
}

impl FileRow {
    /// What stands behind the name: size, date and status.
    fn cells(&self, cx: &App) -> Vec<Div> {
        let entry = &self.entry;
        let text = || div().w_full().px(px(CELL_PADDING)).truncate();
        let size = column_box(SortKey::Size, self.widths.size).child(
            div()
                .flex()
                .justify_end()
                .px(px(CELL_PADDING))
                .child(div().min_w_0().truncate().child(entry.size.clone())),
        );
        let date = column_box(SortKey::Modified, self.widths.modified)
            .child(text().child(entry.date.clone()));
        let status = self.with_status.then(|| {
            let status = entry.status.map(|status| status_text(status, cx));
            column_box(SortKey::Status, self.widths.status).child(text().children(status))
        });
        [size, date].into_iter().chain(status).collect()
    }
}

/// How far the bar of a file list reaches into the padding around it.
pub(super) const BAR_OUTSET: f32 = 4.;

/// A scrolling list of `count` rows. `rows` is asked for the visible range only.
pub fn file_list(
    id: &'static str,
    count: usize,
    scroll: &UniformListScrollHandle,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<FileRow> + 'static,
) -> AnyElement {
    Scrolled::rows(id, uniform_list(id, count, rows), scroll)
        .size_full()
        // The bar sits in the padding of the panel, so that the rows stay wide.
        .mr(px(-BAR_OUTSET))
        .into_any_element()
}

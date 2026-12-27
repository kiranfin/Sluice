//! A file list that only builds the rows on screen, and its rows. A row can also hold a
//! field, while its name is typed.

use super::text_menu::field_menu;
use std::ops::Range;

use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Div, ElementId, Entity, HighlightStyle,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, Point,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, StyledText,
    UniformListScrollHandle, Window,
    base::Button,
    base::TestSupportExt as _,
    component::{Sizable as _, input::Input},
    div,
    prelude::FluentBuilder as _,
    px, uniform_list,
};
use sluice_core::{ColumnWidths, FileKind, SortKey};

use super::{
    DragChip, DropTarget, FieldState, Status,
    column_header::{CELL_PADDING, NAME_MIN, column_box},
    file_icon, status_text,
};
use crate::theme;

/// How strong the color behind what a filter found is.
const MARK_ALPHA: f32 = 0.34;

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

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type CancelHandler = Box<dyn Fn(&mut Window, &mut App)>;
/// Adds dragging or dropping to the button of a row.
type Extra = Box<dyn FnOnce(Button, &App) -> Button>;

/// One line of a file list.
#[derive(IntoElement)]
pub struct FileRow {
    id: ElementId,
    entry: FileEntry,
    selected: bool,
    with_status: bool,
    widths: ColumnWidths,
    on_click: ClickHandler,
    extras: Vec<Extra>,
    /// The field that takes the place of the name, and what Escape does.
    editing: Option<(Entity<FieldState>, CancelHandler)>,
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
            widths: ColumnWidths::default(),
            on_click: Box::new(on_click),
            extras: Vec::new(),
            editing: None,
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
        let name = name_cell(self.entry.kind, cx);
        let cells = self.cells(cx);
        if let Some((field, on_cancel)) = self.editing {
            let name = name.child(name_field(&field, on_cancel, cx));
            return div()
                .id(self.id)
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
                .into_any_element();
        }
        let note = self.entry.note.clone();
        let text = marked_name(self.entry.name.clone(), self.entry.marked, cx);
        let name = name
            .child(div().min_w_0().truncate().child(text))
            .children(note.map(|note| div().flex_shrink_0().text_color(c.ok).child(note)));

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
            .overflow_hidden()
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
            .children(cells)
            .into_any_element()
    }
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

/// `name` with a color behind the parts a filter found.
pub(super) fn marked_name(name: SharedString, marked: Vec<Range<usize>>, cx: &App) -> StyledText {
    let color = theme::current(cx).colors.status_changed;
    let mark = HighlightStyle {
        background_color: Some(
            Rgba {
                a: MARK_ALPHA,
                ..color
            }
            .into(),
        ),
        ..HighlightStyle::default()
    };
    StyledText::new(name).with_highlights(marked.into_iter().map(|range| (range, mark)))
}

/// The first cell with the icon, which the name or its field follows.
fn name_cell(kind: FileKind, cx: &App) -> Div {
    let text = theme::current(cx).colors.text;
    div()
        .flex_1()
        .min_w(px(NAME_MIN))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(CELL_PADDING - 1.))
        .text_color(text)
        .child(file_icon(kind, cx))
}

/// The field for a name. It keeps clicks and keys to itself, so that the list around it
/// does not select, open or delete while somebody types.
fn name_field(field: &Entity<FieldState>, on_cancel: CancelHandler, cx: &App) -> impl IntoElement {
    let c = &theme::current(cx).colors;
    div()
        .id("row-name")
        .test_support()
        .flex_1()
        .min_w_0()
        .h(px(22.))
        .flex()
        .items_center()
        .rounded(px(5.))
        .border_1()
        .border_color(c.accent)
        .bg(c.bg)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .capture_key_down(move |event, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                on_cancel(window, cx);
            }
        })
        .child(
            Input::new(field)
                .context_menu(field_menu(field))
                .appearance(false)
                .xsmall()
                .text_size(px(13.)),
        )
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

//! The headings above a file list, which sort it and size its columns.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AppContext as _, Div, DragMoveEvent, Empty, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, StatefulInteractiveElement as _, Styled as _,
    Window, base::Button, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};
use sluice_core::{ColumnWidths, SortKey, SortOrder};

use super::icon::icon;
use super::{GUTTER, file_list::BAR_OUTSET};
use crate::{strings, theme};

/// Space at both sides of every column.
pub(super) const CELL_PADDING: f32 = 8.;
/// The name keeps this much of a narrow list. The columns behind it give way, and in a
/// very narrow one they are cut off at the right.
pub(super) const NAME_MIN: f32 = 140.;
/// How much sooner size and date give way than the status.
const EARLY_SHRINK: f32 = 10.;
/// Width of the strip that takes the pointer between two headings.
const GRIP_WIDTH: f32 = 8.;

type PickHandler = Rc<dyn Fn(SortKey, &mut Window, &mut App)>;
type ResizeHandler = Rc<dyn Fn(SortKey, u16, &mut Window, &mut App)>;

/// The box of the column `key`, the same in the header and in the rows, so that both give
/// way alike in a narrow list. Size and date go first, so that the status stays readable.
pub(super) fn column_box(key: SortKey, width: u16) -> Div {
    let least = px(f32::from(ColumnWidths::MIN));
    let mut column = div().w(px(f32::from(width))).min_w(least);
    let shrink = if key == SortKey::Status {
        1.
    } else {
        EARLY_SHRINK
    };
    column.style().flex_shrink = Some(shrink);
    column
}

/// The column border being dragged.
struct Grip {
    header: &'static str,
    key: SortKey,
}

/// Name, size and date, with an arrow at the sorted one.
#[derive(IntoElement)]
pub struct ColumnHeader {
    id: &'static str,
    order: SortOrder,
    widths: ColumnWidths,
    with_status: bool,
    on_pick: PickHandler,
    on_resize: ResizeHandler,
}

impl ColumnHeader {
    /// `on_pick` receives the clicked column.
    pub fn new(
        id: &'static str,
        order: SortOrder,
        on_pick: impl Fn(SortKey, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            order,
            widths: ColumnWidths::default(),
            with_status: false,
            on_pick: Rc::new(on_pick),
            on_resize: Rc::new(|_, _, _, _| {}),
        }
    }

    /// Adds the column that tells how files differ from the server.
    #[must_use]
    pub fn with_status(mut self, with_status: bool) -> Self {
        self.with_status = with_status;
        self
    }

    /// The widths of the columns, which the rows have to use too. `on_resize` receives the
    /// width the user drags a column to.
    #[must_use]
    pub fn widths(
        mut self,
        widths: ColumnWidths,
        on_resize: impl Fn(SortKey, u16, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.widths = widths;
        self.on_resize = Rc::new(on_resize);
        self
    }

    fn heading(&self, index: usize, key: SortKey, label: &'static str, cx: &App) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let active = self.order.key == key;
        let arrow = if self.order.descending { "down" } else { "up" };
        let on_pick = Rc::clone(&self.on_pick);
        Button::new((self.id, index))
            .accessibility_label(label)
            .selected(active)
            .size_full()
            .px(px(CELL_PADDING - 1.))
            .gap(px(4.))
            .when(key == SortKey::Size, gpui_kit::Styled::justify_end)
            .when(key != SortKey::Size, gpui_kit::Styled::justify_start)
            .rounded(px(6.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control).text_color(c.text))
            .on_click(move |_, window, cx| on_pick(key, window, cx))
            .child(label)
            .when(active, |this| {
                this.child(icon(arrow, c.muted).size(px(11.)))
            })
            .into_any_element()
    }

    /// A heading whose left border can be dragged. The right one stays where it is, so the
    /// distance to the pointer is the new width.
    fn sized(&self, index: usize, key: SortKey, label: &'static str, cx: &App) -> Div {
        let (header, on_resize) = (self.id, Rc::clone(&self.on_resize));
        let width = self.widths.of(key).unwrap_or(ColumnWidths::MIN);
        let grip = div()
            .id((grip_id(header), index))
            .absolute()
            .top_0()
            .left(px(-GRIP_WIDTH / 2.))
            .h_full()
            .w(px(GRIP_WIDTH))
            .occlude()
            .cursor_col_resize()
            .on_drag(Grip { header, key }, |_, _, _, cx| cx.new(|_| Empty))
            .test_support();
        column_box(key, width)
            .relative()
            .h_full()
            .on_drag_move::<Grip>(move |event: &DragMoveEvent<Grip>, window, cx| {
                let drag = event.drag(cx);
                if drag.header != header || drag.key != key {
                    return;
                }
                let width = event.bounds.right() - event.event.position.x;
                // Whole pixels, which also is what gets saved.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let width = f32::from(width).round().max(0.) as u16;
                on_resize(key, width, window, cx);
            })
            .child(self.heading(index, key, label, cx))
            .child(grip)
    }
}

/// Name of the grips of a header, for tests and scripts.
fn grip_id(header: &'static str) -> &'static str {
    match header {
        "local-sort" => "local-grip",
        "remote-sort" => "remote-grip",
        _ => "grip",
    }
}

impl RenderOnce for ColumnHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let name = self.heading(0, SortKey::Name, strings::COLUMN_NAME.get(), cx);
        let size = self.sized(1, SortKey::Size, strings::COLUMN_SIZE.get(), cx);
        let date = self.sized(2, SortKey::Modified, strings::COLUMN_MODIFIED.get(), cx);
        let status = self
            .with_status
            .then(|| self.sized(3, SortKey::Status, strings::COLUMN_STATUS.get(), cx));
        div()
            .h(px(26.))
            .flex_shrink_0()
            .flex()
            // The columns end where those of the rows do, beside the bar.
            .pr(px(GUTTER - BAR_OUTSET))
            .overflow_hidden()
            .text_size(px(12.))
            .text_color(muted)
            .child(div().flex_1().min_w(px(NAME_MIN)).h_full().child(name))
            .child(size)
            .child(date)
            .children(status)
    }
}

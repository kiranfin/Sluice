//! The headings above a file list, which also sort it.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};
use sluice_core::{SortKey, SortOrder};

use super::icon::icon;
use crate::{strings, theme};

/// Widths of the columns behind the name, which takes the rest. The rows use them too.
pub(super) const SIZE_WIDTH: f32 = 78.;
pub(super) const DATE_WIDTH: f32 = 116.;
pub(super) const STATUS_WIDTH: f32 = 96.;
/// Space at both sides of every column.
pub(super) const CELL_PADDING: f32 = 8.;

type PickHandler = Rc<dyn Fn(SortKey, &mut Window, &mut App)>;

/// Name, size and date, with an arrow at the sorted one.
#[derive(IntoElement)]
pub struct ColumnHeader {
    id: &'static str,
    order: SortOrder,
    with_status: bool,
    on_pick: PickHandler,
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
            with_status: false,
            on_pick: Rc::new(on_pick),
        }
    }

    /// Adds the column that tells how files differ from the server.
    #[must_use]
    pub fn with_status(mut self, with_status: bool) -> Self {
        self.with_status = with_status;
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
}

fn cell(width: f32) -> Div {
    div().w(px(width)).h_full().flex_shrink_0()
}

impl RenderOnce for ColumnHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let name = self.heading(0, SortKey::Name, strings::COLUMN_NAME, cx);
        let size = self.heading(1, SortKey::Size, strings::COLUMN_SIZE, cx);
        let date = self.heading(2, SortKey::Modified, strings::COLUMN_MODIFIED, cx);
        let status = self.with_status.then(|| {
            cell(STATUS_WIDTH)
                .px(px(CELL_PADDING))
                .flex()
                .items_center()
                .child(strings::COLUMN_STATUS)
        });
        div()
            .h(px(26.))
            .flex_shrink_0()
            .flex()
            .text_size(px(12.))
            .text_color(muted)
            .child(div().flex_1().min_w_0().h_full().child(name))
            .child(cell(SIZE_WIDTH).child(size))
            .child(cell(DATE_WIDTH).child(date))
            .children(status)
    }
}

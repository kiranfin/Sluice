//! Boxes in rows and columns, each row and column named.

use std::rc::Rc;

use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, base::Button, div, px,
};

use super::text_field::LABEL_WIDTH;
use super::tick_box::{Tick, tick_box};
use crate::theme;

const COLUMN_WIDTH: f32 = 92.;

type ClickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Three columns of boxes. A box is counted row by row, from the top left.
#[derive(IntoElement)]
pub struct TickGrid {
    id: &'static str,
    columns: [&'static str; 3],
    rows: [&'static str; 3],
    ticks: [Tick; 9],
    on_click: ClickHandler,
}

impl TickGrid {
    /// `on_click` gets the number of the box.
    pub fn new(
        id: &'static str,
        columns: [&'static str; 3],
        rows: [&'static str; 3],
        ticks: [Tick; 9],
        on_click: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            columns,
            rows,
            ticks,
            on_click: Rc::new(on_click),
        }
    }

    fn cell(&self, index: usize, row: &str, column: &str, cx: &App) -> impl IntoElement + use<> {
        let c = theme::current(cx).colors.clone();
        let tick = self.ticks[index];
        let on_click = Rc::clone(&self.on_click);
        let button = Button::new((self.id, index))
            .accessibility_label(SharedString::from(format!("{row}: {column}")))
            .aria_toggled(tick.toggled())
            .size(px(27.))
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .on_click(move |_, window, cx| on_click(index, window, cx))
            .child(tick_box(tick, false, cx));
        div().w(px(COLUMN_WIDTH)).flex_shrink_0().child(button)
    }
}

impl RenderOnce for TickGrid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let label = || div().w(px(LABEL_WIDTH + 7.)).flex_shrink_0();
        let heading = div()
            .flex()
            .text_size(px(12.))
            .text_color(muted)
            .child(label())
            .children(
                self.columns
                    .map(|column| div().w(px(COLUMN_WIDTH)).pl(px(5.)).child(column)),
            );
        let rows = self.rows.iter().enumerate().map(|(row, name)| {
            let cells = self
                .columns
                .iter()
                .enumerate()
                .map(|(column, may)| self.cell(row * 3 + column, name, may, cx));
            div()
                .flex()
                .items_center()
                .child(label().child(*name))
                .children(cells)
        });
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(2.))
            .child(heading)
            .children(rows)
    }
}

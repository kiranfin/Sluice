//! The list of running and finished transfers.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px, relative,
};
use sluice_core::FileKind;

use super::{file_tile, floating};
use crate::theme;

/// One entry of the popover, already formatted.
#[derive(Debug, Clone)]
pub struct Transfer {
    /// File name.
    pub name: SharedString,
    /// Decides the tile.
    pub kind: FileKind,
    /// Progress in words.
    pub info: SharedString,
    /// Progress from 0 to 100.
    pub percent: u8,
}

/// The popover with one progress bar per transfer.
pub fn transfer_popover(transfers: &[Transfer], cx: &App) -> AnyElement {
    let rows = transfers.iter().map(|transfer| row(transfer, cx));
    floating(cx)
        .w(px(350.))
        .px(px(16.))
        .py(px(8.))
        .child(
            div()
                .id("transfers")
                .max_h(px(402.))
                .overflow_y_scroll()
                .children(rows),
        )
        .into_any_element()
}

fn row(transfer: &Transfer, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let done = transfer.percent >= 100;
    let bar = div().h(px(4.)).rounded(px(4.)).bg(c.line).child(
        div()
            .h_full()
            .rounded(px(4.))
            .w(relative(f32::from(transfer.percent.min(100)) / 100.))
            .bg(if done { c.ok } else { c.accent }),
    );
    let heading = div()
        .flex()
        .justify_between()
        .gap(px(10.))
        .mb(px(6.))
        .child(div().truncate().child(transfer.name.clone()))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(13.))
                .text_color(c.muted)
                .child(transfer.info.clone()),
        );
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .py(px(10.))
        .child(file_tile(transfer.kind, cx))
        .child(div().flex_1().min_w_0().child(heading).child(bar))
        .into_any_element()
}

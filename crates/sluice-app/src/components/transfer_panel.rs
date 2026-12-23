//! The table of running and finished transfers below the file lists.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, Div, FontWeight, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div, px, relative, uniform_list,
};
use sluice_core::FileKind;

use super::file_icon;
use crate::{strings, theme};

/// How one transfer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    /// Waiting or running.
    Busy,
    /// The file is there.
    Done,
    /// It is not, and the status says why.
    Failed,
    /// Stopped by the user.
    Stopped,
}

/// One line of the table, already formatted.
pub struct Transfer {
    /// File name.
    pub name: SharedString,
    /// Server it is transferred with.
    pub server: SharedString,
    /// Decides the icon.
    pub kind: FileKind,
    /// Folder it goes to.
    pub target: SharedString,
    /// Size of the file.
    pub size: SharedString,
    /// Progress from 0 to 100.
    pub percent: u8,
    /// How it stands, in words.
    pub status: SharedString,
    /// Colors the bar and the words.
    pub state: TransferState,
    /// A button at the end of the line.
    pub action: Option<AnyElement>,
}

/// Height of the whole panel; more lines than fit scroll.
const HEIGHT: f32 = 190.;
const ROW_HEIGHT: f32 = 28.;

/// `tools` sit at the right end of the first line. `rows` is asked for the visible ones of
/// `count` lines only.
pub fn transfer_panel(
    count: usize,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<Transfer> + 'static,
    tools: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let heading = div()
        .h(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .pl(px(14.))
        .pr(px(9.))
        .child(
            div()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child(strings::TRANSFERS),
        )
        .children(tools);
    let panel = div()
        .h(px(HEIGHT))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(11.))
        .bg(c.panel)
        .child(heading);
    if count == 0 {
        let empty = div().px(px(14.)).text_color(c.muted);
        return panel
            .child(empty.child(strings::NO_TRANSFERS))
            .into_any_element();
    }
    let list = uniform_list("transfers", count, move |range, window, cx| {
        rows(range, window, cx)
            .into_iter()
            .map(|transfer| row(transfer, cx))
            .collect()
    })
    .size_full();
    panel
        .child(headings(cx))
        .child(div().flex_1().min_h_0().px(px(6.)).pb(px(6.)).child(list))
        .into_any_element()
}

/// The columns, so that headings and lines agree.
fn line(cells: [AnyElement; 7]) -> Div {
    let [name, server, target, size, progress, status, action] = cells;
    let wide = || div().flex_1().min_w_0().px(px(8.));
    let fixed = |width: f32| div().w(px(width)).flex_shrink_0().px(px(8.));
    div()
        .w_full()
        .flex()
        .items_center()
        .child(wide().child(name))
        .child(fixed(120.).child(server))
        .child(wide().child(target))
        .child(fixed(80.).flex().justify_end().child(size))
        .child(fixed(170.).child(progress))
        .child(wide().child(status))
        .child(fixed(42.).child(action))
}

fn headings(cx: &App) -> Div {
    let cells = [
        strings::COLUMN_FILE,
        strings::SERVER,
        strings::COLUMN_TARGET,
        strings::COLUMN_SIZE,
        strings::COLUMN_PROGRESS,
        strings::COLUMN_STATUS,
        "",
    ];
    line(cells.map(|label| div().child(label).into_any_element()))
        .h(px(24.))
        .flex_shrink_0()
        .px(px(6.))
        .text_size(px(12.))
        .text_color(theme::current(cx).colors.muted)
}

fn row(transfer: Transfer, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (fill, ink) = match transfer.state {
        TransferState::Busy => (c.accent, c.muted),
        TransferState::Done => (c.ok, c.muted),
        TransferState::Failed => (c.bad, c.bad),
        TransferState::Stopped => (c.muted, c.muted),
    };
    let percent = transfer.percent.min(100);
    let bar = div()
        .flex_1()
        .h(px(4.))
        .rounded(px(4.))
        .bg(c.control_hover)
        .child(
            div()
                .h_full()
                .rounded(px(4.))
                .w(relative(f32::from(percent) / 100.))
                .bg(fill),
        );
    let name = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_color(c.text)
        .child(file_icon(transfer.kind, cx))
        .child(div().min_w_0().truncate().child(transfer.name));
    let progress = div().flex().items_center().gap(px(8.)).child(bar).child(
        div()
            .w(px(38.))
            .flex()
            .justify_end()
            .child(strings::percent(percent)),
    );
    let status = div().truncate().text_color(ink).child(transfer.status);
    line([
        name.into_any_element(),
        div().truncate().child(transfer.server).into_any_element(),
        div().truncate().child(transfer.target).into_any_element(),
        div().child(transfer.size).into_any_element(),
        progress.into_any_element(),
        status.into_any_element(),
        div().children(transfer.action).into_any_element(),
    ])
    .h(px(ROW_HEIGHT))
    .text_color(c.muted)
    .into_any_element()
}

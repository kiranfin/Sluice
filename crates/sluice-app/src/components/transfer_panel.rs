//! The table of running and finished transfers below the file lists.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement as _, ParentElement as _, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, px, relative, uniform_list,
};
use sluice_core::FileKind;

use super::{GUTTER, Scrolled, file_name::shown};
use super::{file_icon, spoken::spoken};
use crate::{strings, theme};

/// How one transfer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    /// Waiting or running.
    Busy,
    /// It goes on once the user does something.
    Blocked,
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
    /// A button right after the words, for what they ask for.
    pub remedy: Option<AnyElement>,
    /// A button at the end of the line.
    pub action: Option<AnyElement>,
}

/// Height of one line; more lines than fit scroll.
const ROW_HEIGHT: f32 = 28.;
/// The status keeps room for a running transfer with its speed, or for a waiting one with its
/// button, in the smallest window.
const STATUS_WIDTH: f32 = 256.;

/// The body of the lower area. `rows` is asked for the visible ones of `count` lines only.
pub fn transfer_table(
    count: usize,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<Transfer> + 'static,
    cx: &App,
) -> AnyElement {
    if count == 0 {
        let muted = theme::current(cx).colors.muted;
        let empty = div().px(px(14.)).text_color(muted);
        return empty.child(strings::NO_TRANSFERS).into_any_element();
    }
    let list = uniform_list("transfers", count, move |range, window, cx| {
        let first = range.start;
        rows(range, window, cx)
            .into_iter()
            .zip(first..)
            .map(|(transfer, index)| row(index, transfer, cx))
            .collect()
    });
    let list = Scrolled::own_rows("transfers", list).size_full();
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(headings(cx))
        .child(
            div()
                .id("transfer-list")
                .role(Role::List)
                .aria_label(strings::TRANSFERS.get())
                .flex_1()
                .min_h_0()
                .pl(px(6.))
                .pb(px(6.))
                .child(list),
        )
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
        .child(fixed(100.).child(server))
        .child(wide().child(target))
        .child(fixed(80.).flex().justify_end().child(size))
        .child(fixed(150.).child(progress))
        .child(wide().min_w(px(STATUS_WIDTH)).child(status))
        .child(fixed(42.).child(action))
}

fn headings(cx: &App) -> Div {
    let cells = [
        strings::COLUMN_FILE.get(),
        strings::SERVER.get(),
        strings::COLUMN_TARGET.get(),
        strings::COLUMN_SIZE.get(),
        strings::COLUMN_PROGRESS.get(),
        strings::COLUMN_STATUS.get(),
        "",
    ];
    line(cells.map(|label| div().child(label).into_any_element()))
        .h(px(24.))
        .flex_shrink_0()
        .pl(px(6.))
        .pr(px(GUTTER))
        .text_size(px(12.))
        .text_color(theme::current(cx).colors.muted)
}

/// The bar of a transfer with the number behind it.
fn progress_cell(percent: u8, fill: Rgba, cx: &App) -> Div {
    let bar = div()
        .flex_1()
        .h(px(4.))
        .rounded(px(4.))
        .bg(theme::current(cx).colors.control_hover)
        .child(
            div()
                .h_full()
                .rounded(px(4.))
                .w(relative(f32::from(percent) / 100.))
                .bg(fill),
        );
    div().flex().items_center().gap(px(8.)).child(bar).child(
        div()
            .w(px(38.))
            .flex()
            .justify_end()
            .child(strings::percent(percent)),
    )
}

/// What a screen reader says for a line. The progress is left out, as it would be read
/// again with every step.
fn said(transfer: &Transfer) -> SharedString {
    let name = sluice_core::shown_name(&transfer.name);
    let target = sluice_core::shown_name(&transfer.target);
    spoken([
        name.as_ref(),
        &transfer.server,
        &target,
        &transfer.size,
        &transfer.status,
    ])
}

fn row(index: usize, transfer: Transfer, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (fill, ink) = match transfer.state {
        TransferState::Busy => (c.accent, c.muted),
        TransferState::Blocked => (c.status_changed, c.status_changed),
        TransferState::Done => (c.ok, c.muted),
        TransferState::Failed => (c.bad, c.bad),
        TransferState::Stopped => (c.muted, c.muted),
    };
    let said = said(&transfer);
    let name = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_color(c.text)
        .child(file_icon(transfer.kind, cx))
        .child(div().min_w_0().truncate().child(shown(transfer.name)));
    let progress = progress_cell(transfer.percent.min(100), fill, cx);
    let words = div()
        .min_w_0()
        .truncate()
        .text_color(ink)
        .child(shown(transfer.status));
    let status = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(words)
        .children(transfer.remedy);
    line([
        name.into_any_element(),
        div().truncate().child(transfer.server).into_any_element(),
        div()
            .truncate()
            .child(shown(transfer.target))
            .into_any_element(),
        div().child(transfer.size).into_any_element(),
        progress.into_any_element(),
        status.into_any_element(),
        div().children(transfer.action).into_any_element(),
    ])
    .h(px(ROW_HEIGHT))
    .text_color(c.muted)
    .id(("transfer", index))
    .test_support()
    .role(Role::ListItem)
    .aria_label(said)
    .into_any_element()
}

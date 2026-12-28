//! What the table of transfers says about each of them.

use std::ops::Range;

use gpui_kit::{AnyElement, App, ElementId, Entity, IntoElement as _, SharedString, Window};
use sluice_core::FileKind;
use sluice_remote::{Job, Phase};

use crate::{
    components::{ActionButton, ButtonKind, IconButton, Transfer, TransferState, transfer_table},
    format,
    model::{Outcome, TransferItem, Transfers},
    strings,
};

/// The words and color of one entry.
fn state(item: &TransferItem) -> (SharedString, TransferState) {
    let busy = TransferState::Busy;
    match &item.outcome {
        None if item.awaits_login() => (strings::AWAITING_LOGIN.into(), TransferState::Blocked),
        None => {
            let text = match item.control.phase() {
                Phase::Waiting => strings::WAITING.into(),
                Phase::Retrying => strings::RETRYING.into(),
                Phase::Running => running(item),
                Phase::AwaitingLogin => strings::AWAITING_LOGIN.into(),
            };
            (text, busy)
        }
        Some(Outcome::Done) if item.is_upload() => (uploaded(item), TransferState::Done),
        Some(Outcome::Done) => (strings::DOWNLOADED.into(), TransferState::Done),
        Some(Outcome::Failed(reason)) => (reason.clone(), TransferState::Failed),
        Some(Outcome::Cancelled) => (strings::CANCELLED.into(), TransferState::Stopped),
        Some(Outcome::AwaitsDirect(_)) => (strings::NEEDS_ANSWER.into(), busy),
    }
}

/// Which way the bytes go, and how fast.
fn running(item: &TransferItem) -> SharedString {
    let way = if item.is_upload() {
        strings::UPLOADING
    } else {
        strings::DOWNLOADING
    };
    match item.speed() {
        Some(speed) => strings::at_speed(way.get(), &format::speed(speed)).into(),
        None => way.into(),
    }
}

fn uploaded(item: &TransferItem) -> SharedString {
    match item.unkept {
        Some(why) => format!("{}, {}", strings::UPLOADED, strings::without_version(why)).into(),
        None => strings::UPLOADED.into(),
    }
}

/// The folder a file goes to.
fn target(job: &Job) -> String {
    match job {
        Job::Upload { to, .. } => {
            let folder = to.parts().len().saturating_sub(1);
            to.ancestor(folder).as_str().to_owned()
        }
        Job::Download { to, .. } => to
            .parent()
            .map_or_else(String::new, |folder| folder.display().to_string()),
    }
}

/// Stops what runs, starts again what ended badly.
fn action(item: &TransferItem, transfers: &Entity<Transfers>) -> Option<AnyElement> {
    let (id, transfers) = (item.id, transfers.clone());
    let number = usize::try_from(id).unwrap_or(usize::MAX);
    let button = match item.outcome {
        Some(Outcome::Done) => return None,
        None | Some(Outcome::AwaitsDirect(_)) => IconButton::new(
            ("cancel-transfer", number),
            "close",
            strings::CANCEL_TRANSFER,
            move |_, _, cx| transfers.update(cx, |transfers, cx| transfers.cancel(id, cx)),
        ),
        Some(Outcome::Failed(_) | Outcome::Cancelled) => IconButton::new(
            ("retry-transfer", number),
            "retry",
            strings::RETRY_TRANSFER,
            move |_, _, cx| transfers.update(cx, |transfers, cx| transfers.retry(id, cx)),
        ),
    };
    Some(button.into_any_element())
}

/// Asks to log in again, where an entry waits for that.
fn remedy(item: &TransferItem, transfers: &Entity<Transfers>) -> Option<AnyElement> {
    if !item.awaits_login() {
        return None;
    }
    let (id, transfers) = (item.id, transfers.clone());
    let number = usize::try_from(id).unwrap_or(usize::MAX);
    let button = tool(("log-in-transfer", number), strings::LOG_IN.get())
        .on_click(move |_, _, cx| transfers.update(cx, |this, cx| this.want_login(id, cx)));
    Some(button.into_any_element())
}

/// The lines in `range`: what still needs attention first, finished ones last.
fn lines(transfers: &Entity<Transfers>, range: Range<usize>, cx: &App) -> Vec<Transfer> {
    let items = transfers.read(cx).items();
    let finished = |item: &&TransferItem| item.outcome == Some(Outcome::Done);
    let ordered = items
        .iter()
        .filter(|item| !finished(item))
        .chain(items.iter().filter(finished));
    ordered
        .skip(range.start)
        .take(range.len())
        .map(|item| {
            let (status, state) = state(item);
            Transfer {
                name: item.name.clone().into(),
                server: item.server_name.clone().into(),
                kind: FileKind::of(&item.name, false),
                target: target(&item.job).into(),
                size: format::size(item.size).into(),
                percent: item.percent(),
                status,
                state,
                remedy: remedy(item, transfers),
                action: action(item, transfers),
            }
        })
        .collect()
}

/// A small button in the lower area or the status bar.
pub(super) fn tool(id: impl Into<ElementId>, label: &'static str) -> ActionButton {
    ActionButton::new(id, label, ButtonKind::Secondary).small()
}

/// All transfers as a table.
pub(super) fn table(transfers: &Entity<Transfers>, cx: &App) -> AnyElement {
    let count = transfers.read(cx).items().len();
    let source = transfers.clone();
    let rows = move |range, _: &mut Window, cx: &mut App| lines(&source, range, cx);
    transfer_table(count, rows, cx)
}

//! The panel with all transfers below the file lists.

use std::ops::Range;

use gpui_kit::{AnyElement, App, Context, Entity, IntoElement as _, SharedString};
use sluice_core::FileKind;
use sluice_remote::{Job, Phase};

use super::{Page, Shell};
use crate::{
    components::{
        ActionButton, ButtonKind, IconButton, Limits, Split, Transfer, TransferState,
        transfer_panel,
    },
    format,
    model::{Outcome, TransferItem, Transfers},
    strings,
};

/// The words and color of one entry.
fn state(item: &TransferItem) -> (SharedString, TransferState) {
    let busy = TransferState::Busy;
    match &item.outcome {
        None => {
            let text = match item.control.phase() {
                Phase::Waiting => strings::WAITING.into(),
                Phase::Retrying => strings::RETRYING.into(),
                Phase::Running if item.is_upload() => strings::UPLOADING.into(),
                Phase::Running => strings::DOWNLOADING.into(),
            };
            (text, busy)
        }
        Some(Outcome::Done) if item.is_upload() => (strings::UPLOADED.into(), TransferState::Done),
        Some(Outcome::Done) => (strings::DOWNLOADED.into(), TransferState::Done),
        Some(Outcome::Failed(reason)) => (reason.clone(), TransferState::Failed),
        Some(Outcome::Cancelled) => (strings::CANCELLED.into(), TransferState::Stopped),
        Some(Outcome::AwaitsDirect) => (strings::NEEDS_ANSWER.into(), busy),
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
        None | Some(Outcome::AwaitsDirect) => IconButton::new(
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
                action: action(item, transfers),
            }
        })
        .collect()
}

/// How low and how high the transfers can be dragged.
const QUEUE_HEIGHTS: (f32, f32) = (80., 420.);
/// What the page above them keeps.
const PAGE_MIN: f32 = 200.;

impl Shell {
    fn queue_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let transfers = self.transfers.read(cx);
        if self.page != Page::Files || !transfers.is_open() {
            return None;
        }
        let (count, active) = (transfers.items().len(), transfers.active());
        let clear = (count > active).then(|| {
            ActionButton::new(
                "clear-finished",
                strings::CLEAR_FINISHED,
                ButtonKind::Secondary,
            )
            .small()
            .on_click(cx.listener(|this, _, _, cx| {
                this.transfers.update(cx, Transfers::clear_finished);
            }))
            .into_any_element()
        });
        let cancel = (active > 1).then(|| {
            ActionButton::new("cancel-all", strings::CANCEL_ALL, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.transfers.update(cx, Transfers::cancel_all);
                }))
                .into_any_element()
        });
        let close = IconButton::new(
            "close-queue",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, _, cx| this.toggle_queue(cx)),
        );
        let tools = clear
            .into_iter()
            .chain(cancel)
            .chain([close.into_any_element()])
            .collect();
        let source = self.transfers.clone();
        let rows = move |range, _: &mut gpui_kit::Window, cx: &mut App| lines(&source, range, cx);
        Some(transfer_panel(count, rows, tools, cx))
    }

    /// The page with the transfers below it, divided by a line that can be dragged.
    pub(super) fn with_queue(&self, content: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let Some(queue) = self.queue_panel(cx) else {
            return content;
        };
        let height = f32::from(self.catalog.read(cx).settings().layout.bottom_height);
        let limits = Limits {
            sized: QUEUE_HEIGHTS,
            rest: PAGE_MIN,
        };
        let catalog = self.catalog.clone();
        Split::rows("split-bottom", height, limits, content, queue)
            .on_resize(move |height, _, cx| {
                // Heights of a window are far below the largest number that fits.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let height = height.round() as u16;
                catalog.update(cx, |catalog, cx| {
                    catalog.drag_settings(|s| s.layout.bottom_height = height, cx);
                });
            })
            .into_any_element()
    }
}

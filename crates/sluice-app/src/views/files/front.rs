//! What a file view does differently while its tab is not on screen: it leaves the folders
//! and the keyboard alone and catches up when it comes back.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{Context, Window};
use sluice_core::{Entry, RemotePath, ServerId};
use sluice_remote::Job;

use super::{Files, side::Side};
use crate::model::{Arrived, Column, Place};

/// Arrivals are collected this long before the folders are read again.
const REFRESH_DELAY: Duration = Duration::from_millis(300);

/// A view that lies over the columns.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Cover {
    Comparison,
    Search,
    Preview,
}

impl Files {
    /// Whether this is the tab on screen. Coming forward reads both folders again, because
    /// transfers and the user's other tabs may have changed them.
    pub(crate) fn set_front(&mut self, front: bool, cx: &mut Context<Self>) {
        self.front = front;
        self.menu = None;
        // A dialog that is still open has to take the keyboard again.
        self.dialog_return = None;
        if front {
            self.refresh(cx);
            self.compare(cx);
        } else {
            // A half typed name does not wait in a tab in the back.
            for view in [&self.local, &self.remote] {
                view.update(cx, super::column::ColumnView::discard_fields);
            }
        }
        cx.notify();
    }

    /// Puts the keyboard on the column it was last in.
    pub(crate) fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.view(self.active).read(cx);
        view.focus_handle().clone().focus(window, cx);
    }

    /// Puts the keyboard on the column of `side`, if the layout shows it.
    pub(crate) fn focus_side(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        if self.visible_sides(cx).contains(&side) {
            self.activate(side, cx);
            self.take_keyboard(window, cx);
        }
    }

    /// Gives the keyboard back to the columns once what lay over them is gone.
    pub(super) fn uncovered(&mut self, cover: Cover, window: &mut Window, cx: &mut Context<Self>) {
        if self.covered == Some(cover) {
            self.covered = None;
            self.take_keyboard(window, cx);
        }
    }

    /// Whether a question waits in a dialog.
    pub(crate) fn has_question(&self) -> bool {
        self.question.is_some() || self.permissions.is_some() || self.archive.is_some()
    }

    /// Whether something on the server is being changed right now.
    pub(crate) fn is_changing(&self) -> bool {
        self.changing > 0
    }

    /// The folders on screen, to open a second tab with.
    pub(crate) fn folders(&self, cx: &gpui_kit::App) -> Option<(PathBuf, RemotePath)> {
        match (self.place(Side::Local, cx)?, self.place(Side::Remote, cx)?) {
            (Place::Local(local), Place::Remote(remote)) => Some((local, remote)),
            _ => None,
        }
    }

    /// Opens these folders with the next connection instead of the saved ones.
    pub(crate) fn resume_at(&mut self, folders: Option<(PathBuf, RemotePath)>) {
        self.resume = folders;
    }

    /// What the folders on screen hold, for the search. A filter does not hide anything
    /// from it.
    pub(crate) fn entries_on_screen(&self, cx: &gpui_kit::App) -> Vec<(Side, Entry)> {
        let sides = self.visible_sides(cx).iter();
        sides
            .flat_map(|&side| {
                let listed = self.column(side, cx).read(cx).listed();
                let entries: Vec<_> = listed.iter().map(|entry| (side, entry.clone())).collect();
                entries
            })
            .collect()
    }

    /// Selects `name`, scrolls to it and gives its column the keyboard.
    pub(crate) fn reveal(
        &mut self,
        side: Side,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.column(side, cx)
            .update(cx, |column, cx| column.reveal(name, cx));
        self.activate(side, cx);
        self.take_keyboard(window, cx);
    }

    /// Reads both folders again.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        for side in [Side::Local, Side::Remote] {
            self.column(side, cx).update(cx, Column::refresh);
        }
    }

    pub(super) fn arrived(&mut self, arrived: &Arrived, cx: &mut Context<Self>) {
        let ours = self
            .connection(cx)
            .is_some_and(|(server, _)| server.id == arrived.server);
        if ours && self.front {
            // Upload on save sends what the list of this PC has not seen yet.
            if matches!(arrived.job, Job::Upload { .. }) {
                self.refresh_soon(Side::Remote, cx);
            }
            self.refresh_soon(Side::Local, cx);
        }
    }

    /// A save from the editor has arrived on `server`.
    pub(super) fn saved(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let ours = self
            .connection(cx)
            .is_some_and(|(connected, _)| connected.id == *server);
        if ours && self.front {
            self.refresh_soon(Side::Remote, cx);
        }
    }

    /// Reads a folder again shortly, once for many arrivals.
    pub(super) fn refresh_soon(&mut self, side: Side, cx: &mut Context<Self>) {
        let waiting = self.stale.contains(&true);
        self.stale[usize::from(side == Side::Remote)] = true;
        if waiting {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REFRESH_DELAY).await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                let stale = std::mem::take(&mut this.stale);
                for (side, stale) in [Side::Local, Side::Remote].into_iter().zip(stale) {
                    if stale {
                        this.column(side, cx).update(cx, Column::refresh);
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}

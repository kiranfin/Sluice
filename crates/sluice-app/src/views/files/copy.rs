//! Turning "copy this over there" into queued transfers.

use std::{fs, path::PathBuf};

use gpui_kit::Context;
use sluice_core::{CompareRules, Entry, RemotePath};
use sluice_remote::{Folder, Plan, RemoteError, plan_download, plan_upload};

use super::{Files, Question, side::Side};
use crate::{model::Place, strings};

/// How much an upload takes, which decides whether a live server asks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sending {
    /// What the user picked or dragged.
    Picked,
    /// Everything that differs.
    Everything,
}

impl Files {
    /// Copies entries of the folder `from` into the folder `into` of the other side.
    pub(super) fn copy(
        &mut self,
        from: &Place,
        entries: Vec<Entry>,
        into: &Place,
        cx: &mut Context<Self>,
    ) {
        match (from, into) {
            (Place::Local(folder), Place::Remote(into)) => {
                let paths = entries
                    .iter()
                    .map(|entry| folder.join(&entry.name))
                    .collect();
                self.upload(paths, into.clone(), Sending::Picked, cx);
            }
            (Place::Remote(from), Place::Local(into)) => {
                self.download(from.clone(), entries, into.clone(), cx);
            }
            _ => {}
        }
    }

    /// Uploads a file of this PC that was just saved in the editor.
    pub(crate) fn upload_saved(&mut self, path: PathBuf, into: RemotePath, cx: &mut Context<Self>) {
        // Nothing is prepared beside something else, and that must not go unnoticed.
        if self.busy.is_some() {
            self.note = Some(strings::UPLOAD_WAITS.into());
            return cx.notify();
        }
        self.upload(vec![path], into, Sending::Picked, cx);
    }

    pub(super) fn upload(
        &mut self,
        paths: Vec<PathBuf>,
        into: RemotePath,
        sending: Sending,
        cx: &mut Context<Self>,
    ) {
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let rules = CompareRules::new(&server, self.catalog.read(cx).synced());
        let plan = async move { plan_upload(&*files, paths, into, &rules).await };
        self.prepare(Some(sending), plan, cx);
    }

    /// Downloads one server file into the folder of this PC, for the editor which does not
    /// take it.
    pub(crate) fn download_file(
        &mut self,
        remote: &RemotePath,
        known: &Entry,
        cx: &mut Context<Self>,
    ) {
        let local = self.place(Side::Local, cx);
        let (Some(Place::Local(into)), Some(from)) = (local, remote.parent()) else {
            return;
        };
        // The list on screen knows more about it than the editor does.
        let column = self.column(Side::Remote, cx).read(cx);
        let here = matches!(column.place(), Some(Place::Remote(folder)) if *folder == from);
        let listed = column.listed();
        let found = listed.iter().find(|entry| here && entry.name == known.name);
        let entry = found.unwrap_or(known).clone();
        self.download(from, vec![entry], into, cx);
    }

    fn download(
        &mut self,
        from: RemotePath,
        entries: Vec<Entry>,
        into: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let Some((_, files)) = self.connection(cx) else {
            return;
        };
        let plan = async move { plan_download(&*files, from, entries, into).await };
        self.prepare(None, plan, cx);
    }

    /// Looks through the selection in the background. `sending` is `None` for a download.
    fn prepare(
        &mut self,
        sending: Option<Sending>,
        plan: impl Future<Output = Result<Plan, RemoteError>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(strings::PREPARING.get());
        self.note = None;
        self.changing += usize::from(sending.is_some());
        let attempt = self.session.read(cx).attempt();
        let plan = cx.background_executor().spawn(plan);
        let preparing = cx.spawn(async move |this, cx| {
            let plan = plan.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.planned(attempt, sending, plan, cx))
                .ok();
        });
        self.preparing = Some((preparing, sending.is_some()));
        cx.notify();
    }

    /// Gives up looking through the selection. Nothing has been copied yet.
    pub(super) fn stop_preparing(&mut self, cx: &mut Context<Self>) {
        let Some((_, sending)) = self.preparing.take() else {
            return;
        };
        self.changing -= usize::from(sending);
        self.busy = None;
        cx.notify();
    }

    fn planned(
        &mut self,
        attempt: u64,
        sending: Option<Sending>,
        plan: Result<Plan, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        self.changing -= usize::from(sending.is_some());
        // This is the task that ends here, so it must not be cancelled.
        if let Some((preparing, _)) = self.preparing.take() {
            preparing.detach();
        }
        // The answer of a server the user has left.
        if attempt != self.session.read(cx).attempt() {
            return;
        }
        self.busy = None;
        match plan {
            Err(error) => {
                tracing::warn!(%error, "preparing a transfer failed");
                self.note = Some(strings::remote_error(&error));
            }
            Ok(plan) => {
                self.note = strings::plan_note(&plan).map(Into::into);
                for side in [Side::Local, Side::Remote] {
                    self.column(side, cx)
                        .update(cx, crate::model::Column::deselect);
                }
                self.ask_or_start(sending, plan, cx);
            }
        }
        cx.notify();
    }

    /// Starts a plan, unless there is something to ask first.
    fn ask_or_start(&mut self, sending: Option<Sending>, plan: Plan, cx: &mut Context<Self>) {
        if sending == Some(Sending::Everything) && self.asks_live(&plan, cx) {
            self.question = Some(Question::Live {
                plan,
                compared: false,
            });
        } else if plan.newer_targets().next().is_some() {
            let upload = sending.is_some();
            self.question = Some(Question::Overwrite { plan, upload });
        } else {
            self.start(plan, cx);
        }
    }

    /// Creates the folders of a plan and queues its files.
    pub(super) fn start(&mut self, plan: Plan, cx: &mut Context<Self>) {
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let attempt = self.session.read(cx).attempt();
        let Plan {
            folders,
            files: planned,
            ..
        } = plan;
        let side = match folders.first() {
            Some(Folder::Server(_)) => Some(Side::Remote),
            Some(Folder::Local(_)) => Some(Side::Local),
            None => None,
        };
        let on_server = side == Some(Side::Remote);
        self.changing += usize::from(on_server);
        let remote = files.clone();
        let made = cx.background_executor().spawn(async move {
            for folder in folders {
                match folder {
                    Folder::Server(path) => remote.make_folder(path).await?,
                    Folder::Local(path) => fs::create_dir_all(path).map_err(RemoteError::Local)?,
                }
            }
            Ok::<_, RemoteError>(())
        });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            this.update(cx, |this, cx| {
                this.changing -= usize::from(on_server);
                if let Err(error) = made {
                    tracing::warn!(%error, "creating a folder failed");
                    if attempt == this.session.read(cx).attempt() {
                        this.note = Some(strings::remote_error(&error));
                    }
                }
                this.transfers.update(cx, |transfers, cx| {
                    transfers.add(&server.id, &files, planned, cx);
                });
                if let Some(side) = side {
                    this.refresh_soon(side, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

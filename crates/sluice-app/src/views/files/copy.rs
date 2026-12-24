//! Turning "copy this over there" into queued transfers.

use std::{fs, path::PathBuf};

use gpui_kit::Context;
use sluice_core::{CompareRules, Entry, RemotePath};
use sluice_remote::{Folder, Plan, RemoteError, plan_download, plan_upload};

use super::{Files, Question, side::Side};
use crate::{model::Place, strings};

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
                self.upload(paths, into.clone(), cx);
            }
            (Place::Remote(from), Place::Local(into)) => {
                self.download(from.clone(), entries, into.clone(), cx);
            }
            _ => {}
        }
    }

    pub(super) fn upload(&mut self, paths: Vec<PathBuf>, into: RemotePath, cx: &mut Context<Self>) {
        let Some((server, files)) = self.connection(cx) else {
            return;
        };
        let rules = CompareRules::new(&server, self.catalog.read(cx).synced());
        let plan = async move { plan_upload(&*files, paths, into, &rules).await };
        self.prepare(true, plan, cx);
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
        self.prepare(false, plan, cx);
    }

    /// Looks through the selection in the background.
    fn prepare(
        &mut self,
        upload: bool,
        plan: impl Future<Output = Result<Plan, RemoteError>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(strings::PREPARING);
        self.note = None;
        self.changing += usize::from(upload);
        let attempt = self.session.read(cx).attempt();
        let plan = cx.background_executor().spawn(plan);
        cx.spawn(async move |this, cx| {
            let plan = plan.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.planned(attempt, upload, plan, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn planned(
        &mut self,
        attempt: u64,
        upload: bool,
        plan: Result<Plan, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        self.changing -= usize::from(upload);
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
                if plan.newer_targets().next().is_some() {
                    self.question = Some(Question::Overwrite { plan, upload });
                } else {
                    self.start(plan, cx);
                }
            }
        }
        cx.notify();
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
                    Folder::Local(path) => fs::create_dir_all(path)
                        .map_err(|error| RemoteError::Local(error.to_string()))?,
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

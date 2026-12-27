//! Bringing a version back, which is an upload like any other.

use std::path::Path;

use gpui_kit::{Context, SharedString};
use sluice_core::{RemotePath, ServerId, Stamp};
use sluice_remote::{Job, PlannedFile, Replace, Writing};

use super::{Subject, VersionsView};
use crate::{
    model::{Outcome, Restoring, TransferItem},
    strings,
};

/// A version on its way to the server.
pub(super) struct Restore {
    copy: Restoring,
    server: ServerId,
    path: RemotePath,
    /// The version, which is what the server has afterwards.
    version: Stamp,
    /// Whether what it replaces is kept, as far as that was known at the start.
    keeps: bool,
}

/// Whether the item copies the file at `from` to a server.
fn reads(item: &TransferItem, from: &Path) -> bool {
    matches!(&item.job, Job::Upload { from: source, .. } if source == from)
}

impl VersionsView {
    /// Whether an upload to the file is under way, so that another has to wait.
    pub(super) fn busy(&self, subject: &Subject, cx: &gpui_kit::App) -> bool {
        self.transfers.read(cx).items().iter().any(|item| {
            item.is_active()
                && item.server == subject.server
                && matches!(&item.job, Job::Upload { to, .. } if *to == subject.path)
        })
    }

    /// Restores a version, after a question if the file on the server would be lost.
    pub(super) fn restore(&mut self, file: &str, cx: &mut Context<Self>) {
        let Some((subject, _)) = self.version(file) else {
            return;
        };
        if self.busy(subject, cx) {
            return;
        }
        let catalog = self.catalog.read(cx);
        if catalog.keeps(&subject.server, subject.current.size) {
            return self.send(file, cx);
        }
        if let Some(open) = &mut self.open {
            open.asking = Some(file.to_owned());
            self.opening = true;
        }
        cx.notify();
    }

    /// Queues the upload of a version.
    pub(super) fn send(&mut self, file: &str, cx: &mut Context<Self>) {
        let Some((subject, version)) = self.version(file) else {
            return;
        };
        let (subject, size, modified) = (subject.clone(), version.size, version.modified);
        let catalog = self.catalog.read(cx);
        let keeps = catalog.keeps(&subject.server, subject.current.size);
        let content = catalog.vault().content(version);
        let said = match Restoring::copy(&self.data, &content) {
            Ok(copy) => {
                let planned = PlannedFile {
                    job: Job::Upload {
                        from: copy.file().to_owned(),
                        to: subject.path.clone(),
                        writing: Writing::Beside,
                        replace: Replace::Any,
                        keep: None,
                    },
                    name: subject.path.name().to_owned(),
                    size,
                    replaces_newer: None,
                };
                self.restores.push(Restore {
                    copy,
                    server: subject.server.clone(),
                    path: subject.path.clone(),
                    version: Stamp { size, modified },
                    keeps,
                });
                self.transfers.update(cx, |transfers, cx| {
                    transfers.add(&subject.server, &subject.files, vec![planned], cx);
                });
                (strings::RESTORING.into(), true)
            }
            Err(error) => {
                tracing::warn!(%error, "a version cannot be copied");
                (strings::RESTORE_FAILED.into(), false)
            }
        };
        if let Some(open) = &mut self.open {
            open.asking = None;
            open.said = Some(said);
            self.opening = true;
        }
        cx.notify();
    }

    /// Takes in how the restores have ended. A failed one keeps its copy, because the queue
    /// offers to try again.
    pub(super) fn follow_restores(&mut self, cx: &mut Context<Self>) {
        let mut ended = Vec::new();
        let mut said = Vec::new();
        for (index, restore) in self.restores.iter().enumerate() {
            let transfers = self.transfers.read(cx);
            let item = transfers
                .items()
                .iter()
                .find(|item| reads(item, restore.copy.file()));
            match item.map(|item| (&item.outcome, item.unkept)) {
                Some((Some(Outcome::Done), unkept)) => {
                    let kept = restore.keeps && unkept.is_none();
                    ended.push((index, Some(kept)));
                }
                Some((Some(Outcome::Failed(reason)), _)) => {
                    let text = SharedString::from(strings::not_restored(reason));
                    said.push((restore.server.clone(), restore.path.clone(), text));
                }
                // Taken out of the queue, so nobody asks for it again.
                None => ended.push((index, None)),
                Some(_) => {}
            }
        }
        for (server, path, text) in said {
            self.tell(&server, &path, (text, false), cx);
        }
        for (index, kept) in ended.into_iter().rev() {
            let restore = self.restores.remove(index);
            restore.copy.done();
            if let Some(kept) = kept {
                self.arrived(&restore.server, &restore.path, restore.version, kept, cx);
            }
        }
        // The buttons come back once nothing is under way.
        cx.notify();
    }

    fn shows(&self, server: &ServerId, path: &RemotePath) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.subject.server == *server && open.subject.path == *path)
    }

    fn tell(
        &mut self,
        server: &ServerId,
        path: &RemotePath,
        said: (SharedString, bool),
        cx: &mut Context<Self>,
    ) {
        if self.shows(server, path)
            && let Some(open) = &mut self.open
        {
            open.said = Some(said);
            cx.notify();
        }
    }

    /// Reads the list again, which now starts with what the restore replaced.
    fn arrived(
        &mut self,
        server: &ServerId,
        path: &RemotePath,
        version: Stamp,
        kept: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.shows(server, path) {
            return;
        }
        let Some(mut open) = self.open.take() else {
            return;
        };
        open.subject.current = version;
        open.list = self.read(&open.subject, cx);
        let text = if kept {
            strings::RESTORED
        } else {
            strings::RESTORED_ONLY
        };
        open.said = Some((text.into(), true));
        self.open = Some(open);
        cx.notify();
    }
}

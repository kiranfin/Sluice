//! One round over what was saved: look at the files, ask the server, decide, send.

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

use gpui_kit::{AsyncApp, Context, WeakEntity};
use sluice_core::{Entry, EntryKind, MOST_AT_ONCE, RemotePath, Saved, ServerId, Stamp, Verdict};
use sluice_remote::{Job, PlannedFile, RemoteError, RemoteFs};

use super::{
    Saves,
    disk::{Found, Looked, Rules},
    report::{Conflict, Off, Trouble},
};
use crate::{services::Noticed, strings};

/// The files to ask the server about.
struct Work {
    files: Arc<dyn RemoteFs>,
    found: Vec<Found>,
}

/// What goes up, and the folders that are missing for it.
struct Outgoing {
    files: Arc<dyn RemoteFs>,
    folders: Vec<RemotePath>,
    planned: Vec<PlannedFile>,
}

/// What the server folders hold; `None` for one that is not there.
type Listings = HashMap<String, Option<Vec<Entry>>>;

pub(super) async fn run(
    this: WeakEntity<Saves>,
    server: ServerId,
    rules: Rules,
    noticed: Noticed,
    cx: &mut AsyncApp,
) {
    // `None` means that there is nothing more to do, or nobody to tell.
    let _ = steps(&this, &server, rules, noticed, cx).await;
    this.update(cx, |this, cx| this.round_over(&server, cx))
        .ok();
}

async fn steps(
    this: &WeakEntity<Saves>,
    server: &ServerId,
    rules: Rules,
    noticed: Noticed,
    cx: &mut AsyncApp,
) -> Option<()> {
    let Noticed {
        paths,
        lost,
        broken,
    } = noticed;
    let looked = cx.background_executor().spawn(async move {
        match rules.unreadable() {
            Some(off) => Err(off),
            None => Ok(rules.look(paths)),
        }
    });
    let looked = looked.await;
    let sorted = |this: &mut Saves, cx: &mut Context<Saves>| {
        this.sort_out(server, looked, (lost, broken), cx)
    };
    let work = this.update(cx, sorted).ok()??;
    let listed = list_parents(&*work.files, &work.found).await;
    let judged = |this: &mut Saves, cx: &mut Context<Saves>| this.judge(server, work, listed, cx);
    let send = this.update(cx, judged).ok()??;
    let made = make_folders(&*send.files, &send.folders).await;
    this.update(cx, |this, cx| this.send(server, send, made, cx))
        .ok()
}

fn parent(target: &RemotePath) -> RemotePath {
    target.parent().unwrap_or_else(RemotePath::root)
}

/// Reads each folder a file goes to once.
async fn list_parents(files: &dyn RemoteFs, found: &[Found]) -> Result<Listings, RemoteError> {
    let mut listings = Listings::new();
    for file in found {
        let folder = parent(&file.target);
        if listings.contains_key(folder.as_str()) {
            continue;
        }
        let entries = match files.list(folder.clone()).await {
            Ok(entries) => Some(entries),
            Err(RemoteError::NotFound) => None,
            Err(error) => return Err(error),
        };
        listings.insert(folder.as_str().to_owned(), entries);
    }
    Ok(listings)
}

async fn make_folders(files: &dyn RemoteFs, folders: &[RemotePath]) -> Result<(), RemoteError> {
    for folder in folders {
        files.make_folder(folder.clone()).await?;
    }
    Ok(())
}

impl Saves {
    /// Says which files stay here, and remembers them if the connection was the reason.
    fn stay_here(
        &mut self,
        server: &ServerId,
        files: Vec<(String, PathBuf)>,
        error: &RemoteError,
        cx: &mut Context<Self>,
    ) {
        let Some(watched) = self.watched.get_mut(server) else {
            return;
        };
        tracing::warn!(%error, "saved files stay here");
        let (names, paths): (Vec<_>, Vec<_>) = files.into_iter().unzip();
        let again = error.is_connection_lost();
        if again {
            watched.unsent.extend(paths);
        }
        // A refused login is only tried again with a new connection.
        if error.is_offline() {
            watched.retry = Some(Self::retry_later(server.clone(), cx));
        }
        watched.report.trouble = Some(Trouble {
            names,
            reason: strings::remote_error(error).to_string(),
            again,
        });
        cx.notify();
    }

    /// Picks the files the server has to be asked about.
    fn sort_out(
        &mut self,
        server: &ServerId,
        looked: Result<Looked, Off>,
        (lost, broken): (bool, bool),
        cx: &mut Context<Self>,
    ) -> Option<Work> {
        let under_way = self.uploading_to(server, cx);
        let watched = self.watched.get_mut(server)?;
        cx.notify();
        let looked = match looked {
            Err(off) => {
                watched.off = Some(off);
                return None;
            }
            Ok(_) if broken => {
                watched.off = Some(Off::Unwatched);
                return None;
            }
            Ok(looked) => looked,
        };
        for gone in &looked.gone {
            watched.report.conflicts.remove(gone);
        }
        if lost {
            watched.flooded(None, None);
            return None;
        }
        let mut changed = looked.files;
        changed.retain(|file| watched.is_changed(file));
        if changed.len() > MOST_AT_ONCE {
            let first = changed.first().map(|file| file.local.clone());
            watched.flooded(Some(changed.len()), first);
            return None;
        }
        // What could not be sent may be gone or as it was by now.
        let sent_by_now = watched.unsent.is_empty() && changed.is_empty();
        if sent_by_now && watched.report.trouble.as_ref().is_some_and(|one| one.again) {
            watched.report.trouble = None;
        }
        // What the queue is just writing is looked at once it has ended.
        let (busy, found): (Vec<Found>, _) = changed
            .into_iter()
            .partition(|file| under_way.contains(file.target.as_str()));
        watched.held.extend(busy.into_iter().map(|file| file.local));
        (!found.is_empty()).then(|| Work {
            files: Arc::clone(&watched.files),
            found,
        })
    }

    fn uploading_to(&self, server: &ServerId, cx: &Context<Self>) -> HashSet<String> {
        let items = self.transfers.read(cx).items().iter();
        let active = items.filter(|item| item.is_active() && item.server == *server);
        let targets = active.filter_map(|item| match &item.job {
            Job::Upload { to, .. } => Some(to.as_str().to_owned()),
            Job::Download { .. } => None,
        });
        targets.collect()
    }

    /// Decides about each file with what the server holds.
    fn judge(
        &mut self,
        server: &ServerId,
        work: Work,
        listed: Result<Listings, RemoteError>,
        cx: &mut Context<Self>,
    ) -> Option<Outgoing> {
        let watched = self.watched.get_mut(server)?;
        cx.notify();
        let listings = match listed {
            Ok(listings) => listings,
            Err(error) => {
                let stay = work.found.into_iter();
                let stay = stay.map(|file| (file.target.name().to_owned(), file.local));
                self.stay_here(server, stay.collect(), &error, cx);
                return None;
            }
        };
        watched.report.trouble = None;
        let mut send = Outgoing {
            files: work.files,
            folders: Vec::new(),
            planned: Vec::new(),
        };
        let synced = self.catalog.read(cx).synced();
        for file in work.found {
            let folder = parent(&file.target);
            let entries = listings.get(folder.as_str()).and_then(Option::as_ref);
            let there = entries
                .and_then(|entries| entries.iter().find(|one| one.name == file.target.name()));
            let before = watched
                .known
                .as_ref()
                .and_then(|known| known.get(&file.local))
                .map(|seen| seen.stamp);
            let saved = Saved {
                server,
                target: &file.target,
                now: file.now.stamp,
                before,
            };
            match saved.verdict(there, synced) {
                Verdict::Nothing => watched.settled(file.local, file.now),
                Verdict::Conflict => {
                    let conflict = Conflict {
                        local: file.local.clone(),
                        here: file.now.stamp,
                        remote: file.target,
                        there: there
                            .filter(|one| one.kind != EntryKind::Folder)
                            .map(Stamp::of),
                        taken: before.is_none(),
                    };
                    watched.report.conflicts.insert(file.local, conflict);
                }
                Verdict::Upload(replaced) => {
                    if entries.is_none() && !send.folders.contains(&folder) {
                        send.folders.push(folder);
                    }
                    send.planned.push(watched.plan(file, replaced));
                }
            }
        }
        (!send.planned.is_empty()).then_some(send)
    }

    fn send(
        &mut self,
        server: &ServerId,
        send: Outgoing,
        made: Result<(), RemoteError>,
        cx: &mut Context<Self>,
    ) {
        if !self.watched.contains_key(server) {
            return;
        }
        if let Err(error) = made {
            let stay = send.planned.into_iter().filter_map(|file| match file.job {
                Job::Upload { from, .. } => Some((file.name, from)),
                Job::Download { .. } => None,
            });
            self.stay_here(server, stay.collect(), &error, cx);
            return;
        }
        self.transfers.update(cx, |transfers, cx| {
            transfers.add_quietly(server, &send.files, send.planned, cx);
        });
    }
}

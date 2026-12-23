//! The linked folders: comparing them and keeping the two columns together.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use gpui_kit::{App, Context};
use sluice_core::{Entry, EntryKind, Link, Mark, RemotePath, ServerProfile, Stamp, compare};
use sluice_remote::Job;

use super::{Files, side::Side};
use crate::model::{Listing, Place};

/// Whether two folders, one of each side, sit at the same place below the pair.
fn together(link: &Link, one: &Place, other: &Place) -> bool {
    match (one, other) {
        (Place::Local(local), Place::Remote(remote))
        | (Place::Remote(remote), Place::Local(local)) => link.joins(local, remote),
        _ => false,
    }
}

impl Files {
    fn link(&self, cx: &App) -> Option<Link> {
        self.connection(cx)
            .and_then(|(server, _)| Link::of(&server))
    }

    /// The folders on screen, if both can be read and belong together.
    pub(super) fn joined(&self, cx: &App) -> Option<(PathBuf, RemotePath)> {
        let link = self.link(cx)?;
        let local = self.column(Side::Local, cx).read(cx);
        let remote = self.column(Side::Remote, cx).read(cx);
        let readable = *local.listing() == Listing::Ready
            && matches!(remote.listing(), Listing::Ready | Listing::Missing);
        match (local.place()?, remote.place()?) {
            (Place::Local(local), Place::Remote(remote))
                if readable && link.joins(local, remote) =>
            {
                Some((local.clone(), remote.clone()))
            }
            _ => None,
        }
    }

    /// Marks what on this PC differs from the server.
    pub(super) fn compare(&mut self, cx: &mut Context<Self>) {
        let marks = self.marks(cx).unwrap_or_default();
        self.column(Side::Local, cx)
            .update(cx, |column, cx| column.set_marks(marks, cx));
    }

    fn marks(&self, cx: &App) -> Option<HashMap<String, Mark>> {
        let (server, _) = self.connection(cx)?;
        let (_, folder) = self.joined(cx)?;
        let remote = self.column(Side::Remote, cx).read(cx);
        let there: HashMap<&str, &Entry> = remote
            .entries()
            .iter()
            .map(|entry| (entry.name.as_str(), entry))
            .collect();
        let under_way = self.uploading(&server, &folder, cx);
        let local = self.column(Side::Local, cx).read(cx);
        let marks = local.entries().iter().filter_map(|entry| {
            if server.ignore.matches(&entry.name) || under_way.contains(&entry.name) {
                return None;
            }
            let other = there.get(entry.name.as_str()).copied();
            let mark = compare(entry, other)?;
            // Servers that do not keep file times: trust what the last transfer left.
            let unchanged = other.is_some_and(|other| {
                mark != Mark::New
                    && folder.join(&entry.name).is_some_and(|path| {
                        let synced = self.catalog.read(cx).synced();
                        synced.unchanged(&server.id, &path, Stamp::of(entry), Stamp::of(other))
                    })
            });
            (!unchanged).then(|| (entry.name.clone(), mark))
        });
        Some(marks.collect())
    }

    /// Names in `folder` that are being uploaded right now.
    fn uploading(&self, server: &ServerProfile, folder: &RemotePath, cx: &App) -> HashSet<String> {
        let depth = folder.parts().len();
        let transfers = self.transfers.read(cx);
        let active = transfers
            .items()
            .iter()
            .filter(|item| item.is_active() && item.server == server.id);
        active
            .filter_map(|item| match &item.job {
                Job::Upload { to, .. } if to.parts().starts_with(&folder.parts()) => {
                    to.parts().get(depth).map(|name| (*name).to_owned())
                }
                _ => None,
            })
            .collect()
    }

    /// What "upload all" would send: the marked entries on screen that may replace theirs.
    pub(super) fn pending(&self, cx: &App) -> Vec<Entry> {
        let local = self.column(Side::Local, cx).read(cx);
        local
            .shown()
            .iter()
            .filter(|entry| local.mark(&entry.name).is_some_and(Mark::is_uploadable))
            .cloned()
            .collect()
    }

    /// Whether folders on screen exist on both sides, which are not looked into.
    pub(super) fn has_unchecked_folders(&self, cx: &App) -> bool {
        let local = self.column(Side::Local, cx).read(cx);
        local
            .shown()
            .iter()
            .any(|entry| entry.kind == EntryKind::Folder && local.mark(&entry.name).is_none())
    }

    /// Keeps the other column at the counterpart of the folder the user goes to.
    pub(super) fn follow_navigation(
        &mut self,
        side: Side,
        from: Option<&Place>,
        cx: &mut Context<Self>,
    ) {
        let (Some(link), Some(from), Some(other), Some(to)) = (
            self.link(cx),
            from,
            self.place(side.other(), cx),
            self.place(side, cx),
        ) else {
            return;
        };
        if !together(&link, from, &other) {
            return;
        }
        let counterpart = match &to {
            Place::Local(folder) => link.remote_for(folder).map(Place::Remote),
            Place::Remote(folder) => link.local_for(folder).map(Place::Local),
        };
        if let Some(counterpart) = counterpart {
            self.column(side.other(), cx)
                .update(cx, |column, cx| column.open(counterpart, cx));
        }
    }

    /// The two folders on screen, if the server has no pair yet and these make sense as one.
    pub(super) fn linkable(&self, cx: &App) -> Option<(PathBuf, RemotePath)> {
        let (server, _) = self.connection(cx)?;
        if Link::of(&server).is_some() {
            return None;
        }
        let local = self.column(Side::Local, cx).read(cx);
        let remote = self.column(Side::Remote, cx).read(cx);
        if *local.listing() != Listing::Ready || *remote.listing() != Listing::Ready {
            return None;
        }
        match (local.place()?, remote.place()?) {
            // The home folder or a whole drive is where one starts, not what one publishes.
            (Place::Local(local), Place::Remote(remote))
                if local.parent().is_some() && local != Path::new(&self.services.home) =>
            {
                Some((local.clone(), remote.clone()))
            }
            _ => None,
        }
    }

    pub(super) fn link_folders(&mut self, cx: &mut Context<Self>) {
        let (Some((local, remote)), Some((mut server, _))) =
            (self.linkable(cx), self.connection(cx))
        else {
            return;
        };
        server.local_dir = Some(local);
        server.remote_dir = Some(remote.as_str().to_owned());
        self.catalog
            .update(cx, |catalog, cx| catalog.save_server(server, cx));
    }
}

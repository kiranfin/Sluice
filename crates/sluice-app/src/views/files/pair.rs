//! The linked folders: comparing what is in them.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use gpui_kit::{App, Context};
use sluice_core::{Entry, EntryKind, Links, Mark, RemotePath, ServerProfile};
use sluice_remote::Job;

use super::{Files, side::Side};
use crate::{
    model::{Listing, Place},
    strings,
};

impl Files {
    pub(super) fn links(&self, cx: &App) -> Option<Links> {
        self.connection(cx).map(|(server, _)| Links::of(&server))
    }

    /// The folders on screen, if both can be read and belong together.
    pub(super) fn joined(&self, cx: &App) -> Option<(PathBuf, RemotePath)> {
        let links = self.links(cx)?;
        let local = self.column(Side::Local, cx).read(cx);
        let remote = self.column(Side::Remote, cx).read(cx);
        let readable = *local.listing() == Listing::Ready
            && matches!(remote.listing(), Listing::Ready | Listing::Missing);
        match (local.place()?, remote.place()?) {
            (Place::Local(local), Place::Remote(remote))
                if readable && links.joins(local, remote) =>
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
            let path = folder.join(&entry.name)?;
            let synced = self.catalog.read(cx).synced();
            let mark = synced.compare(&server.id, &path, entry, other)?;
            Some((entry.name.clone(), mark))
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

    /// What "upload all" would send: the marked entries of the folder that may replace
    /// theirs, also those a filter hides.
    pub(super) fn pending(&self, cx: &App) -> Vec<Entry> {
        let local = self.column(Side::Local, cx).read(cx);
        local
            .listed()
            .iter()
            .filter(|entry| local.mark(&entry.name).is_some_and(Mark::is_uploadable))
            .cloned()
            .collect()
    }

    /// Whether folders on screen exist on both sides, which are not looked into.
    pub(super) fn has_unchecked_folders(&self, cx: &App) -> bool {
        let local = self.column(Side::Local, cx).read(cx);
        local
            .listed()
            .iter()
            .any(|entry| entry.kind == EntryKind::Folder && local.mark(&entry.name).is_none())
    }

    /// Whether the server links folders, but not the two on screen.
    pub(super) fn apart(&self, cx: &App) -> bool {
        let linking = self.links(cx).is_some_and(|links| !links.is_empty());
        let ready = |side| *self.column(side, cx).read(cx).listing() == Listing::Ready;
        linking && ready(Side::Local) && ready(Side::Remote) && self.joined(cx).is_none()
    }

    /// The two folders on screen, if they are not linked yet and make sense as a pair.
    pub(super) fn linkable(&self, cx: &App) -> Option<(PathBuf, RemotePath)> {
        let links = self.links(cx)?;
        let local = self.column(Side::Local, cx).read(cx);
        let remote = self.column(Side::Remote, cx).read(cx);
        if *local.listing() != Listing::Ready || *remote.listing() != Listing::Ready {
            return None;
        }
        match (local.place()?, remote.place()?) {
            // The home folder or a whole drive is where one starts, not what one publishes.
            (Place::Local(local), Place::Remote(remote))
                if local.parent().is_some()
                    && local != Path::new(&self.services.home)
                    && !links.joins(local, remote) =>
            {
                Some((local.clone(), remote.clone()))
            }
            _ => None,
        }
    }

    pub(super) fn link_folders(&mut self, cx: &mut Context<Self>) {
        let (Some((local, remote)), Some((server, _))) = (self.linkable(cx), self.connection(cx))
        else {
            return;
        };
        let link = move |server: &mut ServerProfile| server.link(local.clone(), &remote);
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_server(&server.id, link, cx);
        });
        self.say(strings::FOLDERS_LINKED, None, cx);
    }
}

//! Showing what differs in a selected file that stands on both sides, and what an earlier
//! upload replaced.

use gpui_kit::{App, Context};
use sluice_core::{Entry, EntryKind, Mark, Stamp};

use super::{Files, FilesEvent, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::{Origin, Place, Version, Versions},
    strings,
    views::versions::Subject,
};

impl Files {
    /// The only selected entry, if it is a file.
    fn selected_file(&self, cx: &App) -> Option<Entry> {
        let (_, _, entries) = self.selection(cx)?;
        let [entry] = entries.as_slice() else {
            return None;
        };
        (entry.kind == EntryKind::File).then(|| entry.clone())
    }

    /// The selected server file, to look up its earlier versions.
    fn versions_subject(&self, cx: &App) -> Option<Subject> {
        let entry = self.selected_file(cx)?;
        let (_, Place::Remote(folder), _) = self.selection(cx)? else {
            return None;
        };
        let (server, files) = self.connection(cx)?;
        Some(Subject {
            path: folder.join(&entry.name)?,
            current: Stamp {
                size: entry.size,
                modified: entry.modified,
            },
            server: server.id,
            server_name: server.name.into(),
            files,
        })
    }

    /// The menu entry for a selected server file.
    pub(super) fn versions_line(&self, cx: &Context<Self>) -> Option<MenuLine> {
        self.versions_subject(cx)?;
        let view = cx.entity();
        let item = MenuItem::new(strings::EARLIER_VERSIONS, move |_, cx| {
            view.update(cx, |this, cx| {
                if let Some(subject) = this.versions_subject(cx) {
                    cx.emit(FilesEvent::Versions(Box::new(subject)));
                }
            });
        });
        Some(MenuLine::Item(item))
    }

    /// The two versions of the selected file, if it is marked as differing from the other
    /// side.
    fn selected_versions(&self, cx: &App) -> Option<Versions> {
        let name = self.selected_file(cx)?.name;
        let (local, remote) = self.joined(cx)?;
        let (server, files) = self.connection(cx)?;
        let here = self.column(Side::Local, cx).read(cx);
        if !matches!(here.mark(&name)?, Mark::Changed | Mark::ServerNewer) {
            return None;
        }
        let stamp = |entries: &[Entry]| {
            let entry = entries.iter().find(|entry| entry.name == name)?;
            Some(Stamp {
                size: entry.size,
                modified: entry.modified,
            })
        };
        let there = self.column(Side::Remote, cx).read(cx);
        let old = Version {
            title: server.name.into(),
            stamp: stamp(there.entries()),
            source: Origin::Server(files, remote.join(&name)?),
        };
        let new = Version {
            title: strings::THIS_PC.into(),
            stamp: stamp(here.entries()),
            source: Origin::Local(local.join(&name)),
        };
        Some(Versions {
            place: remote.as_str().to_owned().into(),
            name,
            old,
            new,
        })
    }

    /// The menu entry for a selected file, dimmed where there is nothing to compare.
    pub(super) fn differences_line(&self, cx: &Context<Self>) -> Option<MenuLine> {
        self.selected_file(cx)?;
        let view = cx.entity();
        let item = MenuItem::new(strings::SHOW_DIFFERENCES, move |_, cx| {
            view.update(cx, |this, cx| {
                if let Some(versions) = this.selected_versions(cx) {
                    cx.emit(FilesEvent::Differences {
                        versions: Box::new(versions),
                        from_comparison: false,
                    });
                }
            });
        });
        Some(MenuLine::Item(
            item.enabled(self.selected_versions(cx).is_some()),
        ))
    }
}

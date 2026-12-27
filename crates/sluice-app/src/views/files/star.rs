//! The star in the path bar: folders to come back to and the linked pairs.

use std::path::PathBuf;

use gpui_kit::{AnyElement, App, Context, Entity, IntoElement as _, SharedString, Window};
use sluice_core::{Bookmark, FolderPair, RemotePath, ServerProfile};

use super::{Files, FilesEvent, column::ColumnView, command::Command, side::Request, side::Side};
use crate::{
    components::{IconButton, MenuItem, MenuLine},
    format,
    model::{Phase, Place},
    strings,
};

/// The most letters of a path in the menu of the star.
const MENU_PATH: usize = 48;

/// A bookmark as a person writes it.
pub(crate) fn mark_text(mark: &Bookmark) -> String {
    match mark {
        Bookmark::Local(path) => path.display().to_string(),
        Bookmark::Remote(path) => path.clone(),
    }
}

fn mark_of(place: &Place) -> Bookmark {
    match place {
        Place::Local(path) => Bookmark::Local(path.clone()),
        Place::Remote(path) => Bookmark::Remote(path.as_str().to_owned()),
    }
}

fn place_of(mark: &Bookmark) -> Place {
    match mark {
        Bookmark::Local(path) => Place::Local(path.clone()),
        Bookmark::Remote(path) => Place::Remote(RemotePath::parse(path)),
    }
}

/// An entry of the star's menu that does something with the file view.
fn entry(
    label: impl Into<SharedString>,
    view: &Entity<Files>,
    act: impl Fn(&mut Files, &mut Window, &mut Context<Files>) + 'static,
) -> MenuItem {
    let view = view.clone();
    MenuItem::new(label, move |window, cx| {
        view.update(cx, |files, cx| act(files, window, cx));
    })
}

impl ColumnView {
    /// The star for the folder on screen; lit while that is a bookmark. It needs a
    /// connection, as bookmarks belong to a server.
    pub(super) fn star(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let session = self.session.read(cx);
        if !matches!(session.phase(), Phase::Connected(_)) {
            return None;
        }
        let here = mark_of(self.model.read(cx).place()?);
        let marked = session.server(cx)?.bookmarks.contains(&here);
        let side = self.side;
        let icon = if marked { "star-on" } else { "star" };
        let button = IconButton::new(
            side.id("local-star", "remote-star"),
            icon,
            strings::FOLDER_MARKS,
            cx.listener(move |_, event: &gpui_kit::ClickEvent, _, cx| {
                cx.emit(Request::Star(side, event.position()));
            }),
        );
        Some(button.pressed(marked).into_any_element())
    }
}

impl Files {
    /// The bookmarks of the connected server.
    pub(crate) fn bookmarks(&self, cx: &App) -> Vec<Bookmark> {
        self.connection(cx)
            .map_or_else(Vec::new, |(server, _)| server.bookmarks)
    }

    /// Shows a bookmarked folder in its column, which gets the keyboard.
    pub(crate) fn open_mark(
        &mut self,
        mark: &Bookmark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let place = place_of(mark);
        let side = Side::of(&place);
        self.column(side, cx)
            .update(cx, |column, cx| column.go_to(place, cx));
        self.activate(side, cx);
        self.take_keyboard(window, cx);
    }

    fn open_pair(&mut self, pair: &FolderPair, cx: &mut Context<Self>) {
        let local = Place::Local(PathBuf::from(&pair.local));
        let remote = Place::Remote(RemotePath::parse(&pair.remote));
        for place in [local, remote] {
            self.column(Side::of(&place), cx)
                .update(cx, |column, cx| column.go_to(place, cx));
        }
    }

    pub(super) fn star_menu(&self, side: Side, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let Some((server, _)) = self.connection(cx) else {
            return Vec::new();
        };
        let view = cx.entity();
        let here = self.place(side, cx).map(|place| mark_of(&place));
        let mut lines = Vec::new();
        if let Some(here) = here.clone() {
            lines.push(MenuLine::Item(Self::keep_entry(&server, here, &view)));
        }
        lines.extend(Self::mark_lines(&server, side, here.as_ref(), &view));
        lines.extend(Self::pair_lines(&server, &view));
        let link = entry(strings::LINK_FOLDERS, &view, |files, window, cx| {
            files.run(Command::LinkFolders, window, cx);
        });
        let id = server.id.clone();
        let manage = entry(strings::MANAGE_FOLDERS, &view, move |_, _, cx| {
            cx.emit(FilesEvent::ManageFolders(id.clone()));
        });
        lines.extend([
            MenuLine::Separator,
            MenuLine::Item(link.enabled(self.linkable(cx).is_some())),
            MenuLine::Item(manage),
        ]);
        lines
    }

    /// Adds or removes the bookmark of the folder on screen.
    fn keep_entry(server: &ServerProfile, here: Bookmark, view: &Entity<Self>) -> MenuItem {
        let marked = server.bookmarks.contains(&here);
        let label = if marked {
            strings::UNMARK_FOLDER
        } else {
            strings::MARK_FOLDER
        };
        let id = server.id.clone();
        entry(label, view, move |files, _, cx| {
            let flip = |server: &mut ServerProfile| {
                server.bookmarks.retain(|mark| *mark != here);
                if !marked {
                    server.bookmarks.push(here.clone());
                }
            };
            files.catalog.update(cx, |catalog, cx| {
                catalog.change_server(&id, flip, cx);
            });
        })
    }

    fn mark_lines(
        server: &ServerProfile,
        side: Side,
        here: Option<&Bookmark>,
        view: &Entity<Self>,
    ) -> Vec<MenuLine> {
        let mut lines = vec![MenuLine::Heading(strings::FOLDER_MARKS.into())];
        let marks = server.bookmarks.iter();
        let of_side = marks.filter(|mark| Side::of(&place_of(mark)) == side);
        lines.extend(of_side.map(|mark| {
            let target = mark.clone();
            let item = entry(
                format::short_path(&mark_text(mark), MENU_PATH),
                view,
                move |files, window, cx| {
                    files.open_mark(&target, window, cx);
                },
            );
            MenuLine::Item(item.enabled(here != Some(mark)))
        }));
        if lines.len() == 1 {
            let none = MenuItem::new(strings::NO_MARKS, |_, _| {}).enabled(false);
            lines.push(MenuLine::Item(none));
        }
        lines
    }

    fn pair_lines(server: &ServerProfile, view: &Entity<Self>) -> Vec<MenuLine> {
        let pairs = server.pairs();
        if pairs.is_empty() {
            return Vec::new();
        }
        let heading = MenuLine::Heading(strings::PAIRS_HEADING.into());
        let entries = pairs.into_iter().map(|pair| {
            let remote = format::short_path(&pair.remote, MENU_PATH);
            let item = entry(pair.name.clone(), view, move |files, _, cx| {
                files.open_pair(&pair, cx);
            });
            MenuLine::Item(item.shortcut(Some(remote.into())))
        });
        std::iter::once(heading).chain(entries).collect()
    }
}

//! What the file view says about itself: a line in the status bar, and problems above the
//! columns.

use gpui_kit::{AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, div};

use super::{Files, command::Command};
use crate::{
    components::{ActionButton, ButtonKind, IconButton, said, strip},
    strings,
};

impl Files {
    /// How the folders stand, for the status bar.
    pub(crate) fn status(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Once a server links folders, the star and the menus are enough to add to them.
        let none = self.links(cx).is_some_and(|links| links.is_empty());
        if none && self.can(Command::LinkFolders, cx) {
            let link = ActionButton::new(
                Command::LinkFolders.id(),
                strings::LINK_FOLDERS,
                ButtonKind::Secondary,
            )
            .small()
            .on_click(cx.listener(|this, _, window, cx| {
                this.run(Command::LinkFolders, window, cx);
            }));
            let offer = said(strings::LINK_OFFER).min_w_0().truncate();
            return vec![offer.into_any_element(), link.into_any_element()];
        }
        let busy = self.busy.map(|busy| (busy.to_owned(), false));
        let line = busy.or_else(|| self.difference(cx));
        // Only the files on screen were looked at, so the folders can be checked, too.
        let unchecked = line.as_ref().is_some_and(|(_, unchecked)| *unchecked);
        let look = (unchecked && self.can(Command::Compare, cx)).then(|| {
            let id = "check-subfolders";
            ActionButton::new(id, strings::CHECK_SUBFOLDERS, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run(Command::Compare, window, cx);
                }))
                .into_any_element()
        });
        let text = line.map(|(text, _)| div().min_w_0().truncate().child(text).into_any_element());
        let stop = self.preparing.is_some().then(|| {
            ActionButton::new("stop-preparing", strings::CANCEL, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|this, _, _, cx| this.stop_preparing(cx)))
                .into_any_element()
        });
        text.into_iter().chain(look).chain(stop).collect()
    }

    /// How the folders differ, and whether that only speaks for the files on screen.
    fn difference(&self, cx: &App) -> Option<(String, bool)> {
        let said = |text: &str| (text.to_owned(), false);
        if self.joined(cx).is_none() {
            return self.apart(cx).then(|| said(strings::NOT_LINKED.get()));
        }
        let count = self.pending_count(cx);
        if count > 0 {
            let changes = strings::changes(count, self.only_files_pending(cx));
            return Some((changes, false));
        }
        // Files under way are not there yet; the transfers say how far they are.
        if self.transfers.read(cx).active() > 0 {
            return None;
        }
        Some(if self.has_unchecked_folders(cx) {
            (strings::FILES_UP_TO_DATE.into(), true)
        } else {
            said(strings::UP_TO_DATE.get())
        })
    }

    /// What went wrong, until the user closes it.
    pub(super) fn note(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let note = self.note.clone()?;
        let close = IconButton::new(
            "close-note",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, _, cx| {
                this.note = None;
                cx.notify();
            }),
        );
        Some(strip(note, Some(close.into_any_element()), cx))
    }
}

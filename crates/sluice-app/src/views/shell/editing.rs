//! What the window says about the files in the editor: the line in the status bar and
//! problems above the columns.

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, div, px,
};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, IconButton, strip},
    format,
    model::{Edit, EditState, Phase, Session, now},
    strings,
};
use jiff::tz::TimeZone;

/// What a button of the status bar does with the edits it stands for.
#[derive(Debug, Clone, Copy)]
enum Act {
    Upload,
    Finish,
}

/// Which edit the status bar speaks about first. Trouble is told whatever tab is on screen.
fn rank(state: &EditState) -> u8 {
    match state {
        EditState::Failed(_)
        | EditState::Held
        | EditState::Conflict(_)
        | EditState::AwaitsDirect(_)
        | EditState::AwaitsRoot => 0,
        EditState::Uploading => 1,
        EditState::Downloading => 2,
        EditState::Parked => 3,
        EditState::Open | EditState::Left => 4,
    }
}

/// The sentence for one edit and what can be done about it.
fn line(edit: &Edit) -> (String, Vec<(&'static str, &'static str, Act)>) {
    let (name, server) = (edit.name(), edit.server_name.as_str());
    let done = ("edit-done", strings::DONE, Act::Finish);
    match &edit.state {
        EditState::Downloading => {
            let cancel = ("edit-done", strings::CANCEL, Act::Finish);
            (strings::edit_downloading(name), vec![cancel])
        }
        EditState::Uploading => (strings::edit_uploading(name), Vec::new()),
        EditState::Conflict(_) | EditState::AwaitsDirect(_) | EditState::AwaitsRoot => {
            (strings::edit_asks(name), Vec::new())
        }
        EditState::Failed(reason) => {
            let retry = ("edit-retry", strings::RETRY, Act::Upload);
            let text = strings::edit_failed(name, server, reason);
            (text, vec![retry, done])
        }
        EditState::Held => {
            let upload = ("edit-retry", strings::UPLOAD_NOW, Act::Upload);
            (strings::edit_held(name, server), vec![upload, done])
        }
        EditState::Parked => (strings::edit_parked(name, server), vec![done]),
        EditState::Open | EditState::Left => {
            let text = match edit.uploaded_at {
                Some(at) => {
                    let when = format::date(at, now(), &TimeZone::system());
                    let said = strings::edit_uploaded(name, &when);
                    match edit.unkept {
                        Some(why) => format!("{said}, {}", strings::without_version(why)),
                        None => said,
                    }
                }
                None => strings::edit_open(name),
            };
            (text, vec![done])
        }
    }
}

impl Shell {
    /// Gives the edits the connection of a tab that has one.
    pub(super) fn attach_edits(&self, session: &Entity<Session>, cx: &mut Context<Self>) {
        let session = session.read(cx);
        let (Phase::Connected(files), Some(server)) = (session.phase(), session.chosen()) else {
            return;
        };
        let (files, server) = (files.clone(), server.clone());
        self.edits
            .update(cx, |edits, cx| edits.attach(&server, &files, cx));
    }

    /// The part of the status bar about the files in another editor, if there is something
    /// to say. The editor inside Sluice says it itself.
    pub(super) fn edit_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let front = self.tabs.front().session.read(cx).chosen();
        let edits = self.edits.read(cx);
        let ours = |edit: &&Edit| Some(&edit.server) == front;
        let listed = |edit: &&Edit| edit.is_open() && edit.page().is_none();
        let edit = edits
            .items()
            .iter()
            .filter(|edit| listed(edit) && (ours(edit) || rank(&edit.state) == 0))
            .min_by_key(|edit| (rank(&edit.state), !ours(edit)))?;
        let open: Vec<u64> = edits
            .items()
            .iter()
            .filter(|edit| listed(edit) && ours(edit))
            .map(|edit| edit.id)
            .collect();
        let calm = edit.state == EditState::Open;
        let (text, buttons) = line(edit);
        // Several files that are fine are told as one, and are finished together.
        let (text, ids) = if calm && open.len() > 1 {
            (strings::edits_open(open.len()), open)
        } else {
            (text, vec![edit.id])
        };
        let buttons = buttons.into_iter().map(|(id, label, act)| {
            let ids = ids.clone();
            ActionButton::new(id, label, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edits.update(cx, |edits, cx| {
                        for &id in &ids {
                            match act {
                                Act::Upload => edits.upload(id, cx),
                                Act::Finish => edits.finish(id, cx),
                            }
                        }
                    });
                }))
        });
        let part = div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .child(div().min_w_0().truncate().child(text))
            .children(buttons);
        Some(part.into_any_element())
    }

    /// Something that went wrong with a file in the editor, until the user closes it.
    pub(super) fn edit_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let notice = self.edits.read(cx).notice()?.clone();
        let close = IconButton::new(
            "close-edit-notice",
            "close",
            strings::CLOSE,
            cx.listener(|this, _, _, cx| {
                this.edits.update(cx, crate::model::Edits::dismiss_notice);
            }),
        );
        Some(strip(notice, Some(close.into_any_element()), cx))
    }
}

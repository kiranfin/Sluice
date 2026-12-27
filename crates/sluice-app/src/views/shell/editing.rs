//! What the window says about the files in the editor: the line in the status bar and
//! problems above the columns.

use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, StatefulInteractiveElement as _, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{Entry, RemotePath, ServerId};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, IconButton, TextButton, strip},
    format,
    model::{Edit, EditState, Phase, Session, now},
    strings, theme,
    views::{editor::EditorView, keys::Action},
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

impl Shell {
    /// The part of the status bar about the editor that is put away: how much is in it, and
    /// what happens there that nobody sees.
    pub(super) fn editor_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let editor = self.editor.read(cx);
        if editor.on_screen(cx) {
            return None;
        }
        let unsaved = editor.unsaved(cx);
        let edits = self.edits.read(cx);
        let shown: Vec<&Edit> = edits
            .items()
            .iter()
            .filter(|edit| edit.is_shown())
            .collect();
        let names: Vec<&str> = shown.iter().map(|edit| edit.name()).collect();
        if names.is_empty() {
            return None;
        }
        let label = strings::files_in_editor(&names);
        let trouble = shown.iter().find(|edit| rank(&edit.state) == 0);
        let busy = shown.iter().find(|edit| edit.state == EditState::Uploading);
        let told = match (trouble, busy) {
            (Some(edit), _) => Some((trouble_line(edit), Some(edit.id))),
            (None, Some(edit)) => Some((strings::edit_uploading(edit.name()), None)),
            (None, None) => None,
        };
        let keys = Action::Editor.written(cx);
        let tip = keys.map_or_else(
            || strings::SHOW_EDITOR.to_owned(),
            |keys| format!("{} ({keys})", strings::SHOW_EDITOR),
        );
        let back = cx.listener(|this, _, window, cx| this.bring_editor(window, cx));
        let mut back = TextButton::new("editor-back", label, tip, back).icon("edit");
        if unsaved > 0 {
            let warn = theme::current(cx).colors.status_changed;
            back = back.followed_by(strings::unsaved_in_editor(unsaved), warn);
        }
        let part = div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.));
        let part = part.child(div().flex_shrink_0().child(back));
        let part = match told {
            Some((text, id)) => Self::told(part, text, id, cx),
            None => part,
        };
        Some(part.into_any_element())
    }

    /// What happens to one of those files, with the way to it if it is in trouble.
    fn told(
        part: gpui_kit::Div,
        text: String,
        id: Option<u64>,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        let color = theme::current(cx).colors.bad;
        let words = div()
            .id("editor-told")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .min_w_0()
            .truncate()
            .child(text);
        let Some(id) = id else {
            return part.child(words);
        };
        let show = ActionButton::new("editor-show", strings::SHOW_FILE, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.bring_editor(window, cx);
                this.editor
                    .update(cx, |editor, cx| editor.show_file(id, cx));
            }));
        part.child(words.text_color(color)).child(show)
    }

    /// Brings back the editor that was put away, if it holds anything.
    pub(super) fn bring_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edits.read(cx).in_editor().is_none() {
            return;
        }
        // Where the keyboard goes back to once it is put away again.
        let files = self.tabs.front().files.clone();
        files.update(cx, |files, cx| files.take_keyboard(window, cx));
        self.editor.update(cx, EditorView::bring_back);
    }

    /// Downloads a file the editor does not take, in a tab that is connected to its server.
    pub(super) fn download_from_editor(
        &mut self,
        server: &ServerId,
        remote: &RemotePath,
        file: &Entry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let connected = |index: &usize| {
            let session = self.tabs.list[*index].session.read(cx);
            session.chosen() == Some(server) && matches!(session.phase(), Phase::Connected(_))
        };
        let front = self.tabs.front;
        let mut order = std::iter::once(front).chain(0..self.tabs.list.len());
        let Some(index) = order.find(connected) else {
            return;
        };
        if index != front {
            self.show_tab(index, window, cx);
        }
        let files = self.tabs.list[index].files.clone();
        files.update(cx, |files, cx| files.download_file(remote, file, cx));
    }
}

/// What is wrong with a file of the editor that nobody sees.
fn trouble_line(edit: &Edit) -> String {
    match edit.state {
        EditState::Failed(_) | EditState::Held => {
            strings::not_arrived(edit.name(), &edit.server_name)
        }
        // A save that waits for sudo has not arrived either, which matters more.
        EditState::AwaitsRoot if edit.has_unsent() => {
            strings::not_arrived(edit.name(), &edit.server_name)
        }
        _ => strings::edit_asks(edit.name()),
    }
}

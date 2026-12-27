//! Ending an edit, and deciding about what an earlier run left. A copy that holds something
//! the server does not have is never deleted without the user's word.

use gpui_kit::Context;
use sluice_core::ServerId;

use super::{Edit, EditQuestion, EditState, Edits};
use crate::{model::LocalEdit, strings};

impl Edits {
    /// What has to be decided now.
    #[must_use]
    pub fn question(&self) -> Option<EditQuestion> {
        if let Some(&id) = self.finishing.first() {
            return Some(EditQuestion::Finish(id));
        }
        let of_state = |edit: &Edit| match edit.state {
            EditState::Conflict(_) => Some((0, EditQuestion::Conflict(edit.id))),
            EditState::AwaitsDirect(_) => Some((1, EditQuestion::Direct(edit.id))),
            // The built-in editor offers it on its own page.
            EditState::AwaitsRoot if !edit.built_in => Some((1, EditQuestion::Root(edit.id))),
            EditState::Left => Some((2, EditQuestion::Leftover(edit.id))),
            _ => None,
        };
        let local = self.local.iter().filter(|edit| edit.is_left());
        let local = local.map(|edit| (2, EditQuestion::Leftover(edit.id)));
        let questions = self.list.iter().filter_map(of_state).chain(local);
        questions
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, question)| question)
    }

    /// The user is done with the file.
    pub fn finish(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.local(id).is_some() {
            return self.close_local(id, cx);
        }
        let Some(edit) = self.item(id) else {
            return;
        };
        // A save that still waits is sent; one that could not be sent needs a word.
        let stuck = !matches!(edit.state, EditState::Open | EditState::Uploading);
        if stuck && edit.has_unsent() {
            if !self.finishing.contains(&id) {
                self.finishing.push(id);
            }
            cx.notify();
        } else {
            self.end(id, cx);
        }
    }

    /// The answer to the question of [`Self::finish`].
    pub fn answer_finish(&mut self, end: bool, cx: &mut Context<Self>) {
        if let Some(&id) = self.finishing.first() {
            self.finishing.remove(0);
            if end {
                self.end(id, cx);
            }
        }
        cx.notify();
    }

    /// The edits with changes, saved or not, that are not on the server. What an earlier run left and
    /// nobody has taken up does not count; it is offered again anyway.
    pub fn unsent(&self) -> impl Iterator<Item = &Edit> {
        let taken_up = self
            .list
            .iter()
            .filter(|edit| edit.state != EditState::Left);
        taken_up.filter(|edit| edit.has_unsent() || edit.has_draft())
    }

    /// Whether a copy is on its way to or from a server.
    #[must_use]
    pub fn is_copying(&self) -> bool {
        let under_way =
            |edit: &Edit| matches!(edit.state, EditState::Uploading | EditState::Downloading);
        let writing = self.local.iter().any(LocalEdit::is_writing);
        writing || self.list.iter().any(under_way)
    }

    /// Stops those copies. The files on this PC stay.
    pub fn cancel_copying(&mut self, cx: &mut Context<Self>) {
        for edit in &self.list {
            if matches!(edit.state, EditState::Uploading | EditState::Downloading) {
                edit.control.cancel();
            }
        }
        cx.notify();
    }

    /// Ends the edits of a server whose connection the user gives up.
    pub fn end_for(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let on = |edit: &&Edit| edit.is_open() && edit.server == *server;
        let ids: Vec<u64> = self.list.iter().filter(on).map(|edit| edit.id).collect();
        for id in ids {
            self.end(id, cx);
        }
    }

    /// Ends an edit, after sending a save that is still waiting.
    fn end(&mut self, id: u64, cx: &mut Context<Self>) {
        self.finishing.retain(|&asked| asked != id);
        let Some(edit) = self.item_mut(id) else {
            return;
        };
        match edit.state {
            EditState::Downloading => {
                edit.control.cancel();
                self.forget(id);
            }
            EditState::Uploading => edit.ending = true,
            EditState::Open if edit.files.is_some() && edit.has_unsent() => {
                edit.ending = true;
                // Not yet marked as under way, so that the upload starts.
                self.upload(id, cx);
            }
            _ => self.ended(id, cx),
        }
        cx.notify();
    }

    /// Takes the edit out; the copy stays if it holds something the server does not have.
    pub(super) fn ended(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(index) = self.list.iter().position(|edit| edit.id == id) else {
            return;
        };
        let edit = self.list.remove(index);
        if !edit.has_unsent() {
            // A draft is not for the server; it stays and is offered at the next start.
            if !edit.has_draft() {
                edit.workspace.remove();
            }
            return;
        }
        if edit.ending {
            let reason = match &edit.state {
                EditState::Failed(reason) => reason.clone(),
                _ => strings::NOT_DECIDED.into(),
            };
            self.tell(strings::kept_copy(edit.name(), &reason), cx);
        }
    }

    /// Takes up a leftover again. It continues once its server is connected.
    pub fn resume(&mut self, id: u64, cx: &mut Context<Self>) -> Option<ServerId> {
        if self.local(id).is_some() {
            self.resume_local(id, cx);
            return None;
        }
        let edit = self.item_mut(id)?;
        edit.state = EditState::Parked;
        let server = edit.server.clone();
        cx.notify();
        Some(server)
    }

    /// Deletes a leftover.
    pub fn discard(&mut self, id: u64, cx: &mut Context<Self>) {
        self.discard_local(id);
        self.forget(id);
        cx.notify();
    }

    /// Leaves a leftover for the next start.
    pub fn later(&mut self, id: u64, cx: &mut Context<Self>) {
        self.list.retain(|edit| edit.id != id);
        self.local.retain(|edit| edit.id != id);
        cx.notify();
    }
}

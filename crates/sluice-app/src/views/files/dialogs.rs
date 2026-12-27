//! The questions of the file view.

mod live;
mod moving;
mod wording;

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    Subscription, Window, div,
};
use sluice_core::Entry;
use sluice_remote::Plan;

use wording::Wording;

use super::{Files, moving::Move, moving::Purpose, side::Side};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, FieldState, TextField},
    model::Place,
    strings, theme,
    views::compare::Deletion,
};
pub(super) use wording::NAMED;

/// What the file view waits for the user to decide.
pub(super) enum Question {
    Delete {
        side: Side,
        folder: Place,
        entries: Vec<Entry>,
    },
    Overwrite {
        plan: Plan,
        upload: bool,
    },
    /// Send all of this to a live server.
    Live {
        plan: Plan,
        /// It comes from the comparison.
        compared: bool,
    },
    /// Move these on a live server.
    Move(Move),
    /// Into which folder these are to move.
    MoveTo {
        from: Place,
        entries: Vec<Entry>,
        field: Entity<FieldState>,
        _enter: Subscription,
    },
    /// Delete what a comparison found on the server only.
    DeleteCompared(Vec<Deletion>),
    /// Something the user only has to know.
    Notice {
        title: SharedString,
        body: SharedString,
        /// What it is about, one line each.
        names: Vec<SharedString>,
    },
}

impl Files {
    /// The open question, which the window draws above everything. Also moves the keyboard
    /// into the dialog and back.
    pub(crate) fn dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let wording = self.wording(cx);
        let open = wording.is_some() || self.permissions.is_some() || self.archive.is_some();
        match (open, self.dialog_return.is_some()) {
            (true, false) => self.enter_dialog(window, cx),
            (false, true) => {
                if let Some(back) = self.dialog_return.take() {
                    back.focus(window, cx);
                }
            }
            _ => {}
        }
        if std::mem::take(&mut self.refocus) {
            self.focus_dialog(window, cx);
        }
        let rights = self.permissions.as_ref();
        let rights = rights.map(|open| open.view.clone().into_any_element());
        let archive = self.archive.as_ref();
        let archive = archive.map(|open| open.view.clone().into_any_element());
        wording
            .map(|wording| {
                self.asked_direct.clone_from(&wording.direct);
                self.draw(wording, cx)
            })
            .or(rights)
            .or(archive)
    }

    fn wording(&self, cx: &Context<Self>) -> Option<Wording> {
        if let Some(question) = &self.question {
            let server = self.session.read(cx).server(cx);
            let name = server.map_or("", |server| server.name.as_str());
            let mut wording = question.wording(name, self.keeps_replaced(question, cx));
            if question.deletes_on_server() && server.is_some_and(|server| server.production) {
                live::mark_deleting(&mut wording, name);
            }
            return Some(wording);
        }
        self.direct_wording(cx)
    }

    /// Whether every newer server file an upload would replace is kept.
    fn keeps_replaced(&self, question: &Question, cx: &Context<Self>) -> bool {
        let (Question::Overwrite { plan, upload: true } | Question::Live { plan, .. }) = question
        else {
            return false;
        };
        let catalog = self.catalog.read(cx);
        let server = self.session.read(cx).chosen();
        server.is_some_and(|server| plan.newer_sizes().all(|size| catalog.keeps(server, size)))
    }

    /// The question for writing directly, for one server and one reason at a time. It stays with the server
    /// on screen, so that the buttons never change their meaning under the pointer.
    fn direct_wording(&self, cx: &Context<Self>) -> Option<Wording> {
        let transfers = self.transfers.read(cx);
        let shown = transfers
            .awaiting_direct()
            .find(|item| self.asked_direct.contains(&item.id));
        let first = shown.or_else(|| transfers.awaiting_direct().next())?;
        let reason = first.direct_reason()?;
        let (ids, names): (Vec<u64>, Vec<String>) = transfers
            .awaiting_direct()
            .filter(|item| item.server == first.server && item.direct_reason() == Some(reason))
            .map(|item| (item.id, item.name.clone()))
            .unzip();
        let title = strings::direct_title(&names, &first.server_name);
        let body = strings::direct_body(reason);
        let mut wording = Wording::danger(title, body, strings::WRITE_DIRECTLY);
        wording.direct = ids;
        Some(wording)
    }

    fn enter_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog_return = window
            .focused(cx)
            .or_else(|| Some(self.dialog_focus.clone()));
        self.focus_dialog(window, cx);
    }

    fn focus_dialog(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.dialog_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn draw(&self, wording: Wording, cx: &mut Context<Self>) -> AnyElement {
        let color = theme::current(cx).colors.muted;
        let body = div().text_color(color).child(wording.body);
        let cancel = wording.cancel.then(|| {
            ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
        });
        let (label, kind) = wording.confirm;
        let confirm = ActionButton::new("dialog-confirm", label, kind)
            .on_click(cx.listener(|this, _, _, cx| this.confirm(cx)));
        let view = cx.entity();
        let mut dialog = Dialog::new(wording.title, &self.dialog_focus, move |_, cx| {
            view.update(cx, Files::cancel);
        })
        .live(wording.live);
        if let Some(field) = &wording.field {
            dialog = dialog.child(TextField::new("move-target", strings::TARGET_FOLDER, field));
        }
        dialog = dialog.child(body);
        if !wording.names.is_empty() {
            let lines = wording
                .names
                .into_iter()
                .map(|name| div().truncate().child(name));
            dialog = dialog.child(div().flex().flex_col().children(lines));
        }
        dialog
            .buttons(std::iter::once(confirm).chain(cancel))
            .into_any_element()
    }

    pub(super) fn confirm(&mut self, cx: &mut Context<Self>) {
        match self.question.take() {
            Some(Question::Delete {
                folder, entries, ..
            }) => self.delete(folder, entries, cx),
            Some(Question::Overwrite { plan, .. } | Question::Live { plan, .. }) => {
                self.send(plan, cx);
            }
            Some(Question::DeleteCompared(deletions)) => self.delete_compared(deletions, cx),
            Some(Question::Move(wanted)) => self.start_move(wanted, Purpose::Move, cx),
            Some(Question::MoveTo {
                from,
                entries,
                field,
                ..
            }) => {
                let text = field.read(cx).value();
                self.move_typed((from, entries), &text, cx);
            }
            Some(Question::Notice { .. }) => {}
            None => self.answer_direct(true, cx),
        }
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.question.take().is_none() {
            self.answer_direct(false, cx);
        }
        cx.notify();
    }

    /// Answers for exactly the uploads the dialog named.
    fn answer_direct(&mut self, allow: bool, cx: &mut Context<Self>) {
        let ids = std::mem::take(&mut self.asked_direct);
        self.transfers.update(cx, |transfers, cx| {
            transfers.answer_direct(&ids, allow, cx);
        });
    }
}

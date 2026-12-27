//! The questions of the file view.

mod live;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div,
};
use sluice_core::{Entry, EntryKind};
use sluice_remote::Plan;

use super::{Files, side::Side};
use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    model::Place,
    strings::{self, Text},
    theme,
    views::compare::Deletion,
};

/// A question names this many entries and counts the others.
pub(super) const NAMED: usize = 5;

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

/// The words of one dialog.
struct Wording {
    /// The uploads it is about, if it asks about writing into the files directly.
    direct: Vec<u64>,
    title: SharedString,
    body: SharedString,
    /// What it is about, one line each, if the title cannot say it.
    names: Vec<SharedString>,
    confirm: (&'static str, ButtonKind),
    /// Whether there is something to decline.
    cancel: bool,
    /// Whether it is about a live server, which its header says.
    live: bool,
}

impl Wording {
    fn danger(title: String, body: Text, confirm: Text) -> Self {
        Self {
            direct: Vec::new(),
            title: title.into(),
            body: body.into(),
            names: Vec::new(),
            confirm: (confirm.get(), ButtonKind::Danger),
            cancel: true,
            live: false,
        }
    }
}

impl Question {
    /// Whether it is the question before something on the server is deleted.
    fn deletes_on_server(&self) -> bool {
        let here = Side::Remote;
        matches!(self, Self::Delete { side, .. } if *side == here)
            || matches!(self, Self::DeleteCompared(_))
    }

    /// `kept` says whether what an overwrite replaces on the server is kept.
    fn wording(&self, server: &str, kept: bool) -> Wording {
        match self {
            Self::Delete { side, entries, .. } => {
                let names: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
                let (body, confirm, from) = match side {
                    Side::Local => (strings::DELETE_ON_PC, strings::TO_BIN, None),
                    Side::Remote => (
                        strings::DELETE_ON_SERVER,
                        strings::DELETE_FOR_GOOD,
                        Some(server),
                    ),
                };
                Wording::danger(strings::delete_title(&names, from), body, confirm)
            }
            Self::Overwrite { plan, upload } => {
                let names: Vec<String> = plan.newer_targets().map(str::to_owned).collect();
                let body = match (upload, kept) {
                    (true, true) => strings::OVERWRITE_SERVER_KEPT,
                    (true, false) => strings::OVERWRITE_SERVER,
                    (false, _) => strings::OVERWRITE_LOCAL,
                };
                Wording::danger(strings::overwrite_title(&names), body, strings::OVERWRITE)
            }
            Self::Live { plan, compared } => live::upload_wording(plan, server, *compared, kept),
            Self::DeleteCompared(deletions) => compared_wording(deletions, server),
            Self::Notice { title, body, names } => Wording {
                direct: Vec::new(),
                title: title.clone(),
                body: body.clone(),
                names: names.clone(),
                confirm: (strings::OK.get(), ButtonKind::Primary),
                cancel: false,
                live: false,
            },
        }
    }
}

/// The question before something that only the server has is deleted.
fn compared_wording(deletions: &[Deletion], server: &str) -> Wording {
    let lines: Vec<String> = deletions.iter().map(|one| one.line.clone()).collect();
    let title = strings::delete_title(&lines, Some(server));
    let mut wording = Wording::danger(title, strings::DELETE_ON_SERVER, strings::DELETE_FOR_GOOD);
    if deletions.iter().any(|one| one.kind == EntryKind::Folder) {
        let body = format!("{} {}", wording.body, strings::DELETE_FOLDERS_TOO);
        wording.body = body.into();
    }
    let named: Vec<String> = deletions
        .iter()
        .map(|one| match one.kind {
            EntryKind::Folder => format!("{}{}", one.line, strings::folder_holds(one.contains)),
            EntryKind::File => one.line.clone(),
        })
        .collect();
    wording.names = shortened(&named);
    wording
}

/// The first names, one line each, and how many more there are.
fn shortened(names: &[String]) -> Vec<SharedString> {
    let more = names.len().saturating_sub(NAMED);
    let rest = (more > 0).then(|| strings::and_more(more));
    let first = names.iter().take(NAMED).cloned();
    first.chain(rest).map(SharedString::from).collect()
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
        .live(wording.live)
        .child(body);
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

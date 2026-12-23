//! The questions of the file view.

use gpui_kit::{
    AnyElement, Context, Focusable as _, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div,
};
use sluice_core::Entry;
use sluice_remote::Plan;

use super::{Files, side::Side};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, TextField},
    model::Place,
    strings, theme,
};

/// What the file view waits for the user to decide.
pub(super) enum Question {
    Delete {
        side: Side,
        folder: Place,
        entries: Vec<Entry>,
    },
    Rename {
        folder: Place,
        from: String,
        error: Option<&'static str>,
    },
    NewFolder {
        folder: Place,
        error: Option<&'static str>,
    },
    Overwrite {
        plan: Plan,
        upload: bool,
    },
}

/// The words of one dialog.
struct Wording {
    title: SharedString,
    body: Option<&'static str>,
    field: bool,
    error: Option<&'static str>,
    confirm: (&'static str, ButtonKind),
}

impl Wording {
    fn danger(title: String, body: &'static str, confirm: &'static str) -> Self {
        Self {
            title: title.into(),
            body: Some(body),
            field: false,
            error: None,
            confirm: (confirm, ButtonKind::Danger),
        }
    }

    fn name(title: &'static str, confirm: &'static str, error: Option<&'static str>) -> Self {
        Self {
            title: title.into(),
            body: None,
            field: true,
            error,
            confirm: (confirm, ButtonKind::Primary),
        }
    }
}

impl Question {
    fn wording(&self) -> Wording {
        match self {
            Self::Delete { side, entries, .. } => {
                let names: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
                let (body, confirm) = match side {
                    Side::Local => (strings::DELETE_ON_PC, strings::TO_BIN),
                    Side::Remote => (strings::DELETE_ON_SERVER, strings::DELETE_FOR_GOOD),
                };
                Wording::danger(strings::delete_title(&names), body, confirm)
            }
            Self::Rename { error, .. } => Wording::name(strings::RENAME, strings::RENAME, *error),
            Self::NewFolder { folder, error } => {
                let title = match Side::of(folder) {
                    Side::Local => strings::NEW_FOLDER_ON_PC,
                    Side::Remote => strings::NEW_FOLDER_ON_SERVER,
                };
                Wording::name(title, strings::CREATE, *error)
            }
            Self::Overwrite { plan, upload } => {
                let names: Vec<String> = plan.newer_targets().map(str::to_owned).collect();
                let body = if *upload {
                    strings::OVERWRITE_SERVER
                } else {
                    strings::OVERWRITE_LOCAL
                };
                Wording::danger(strings::overwrite_title(&names), body, strings::OVERWRITE)
            }
        }
    }

    /// What the name field holds when the dialog opens.
    fn typed(&self) -> String {
        match self {
            Self::Rename { from, .. } => from.clone(),
            _ => String::new(),
        }
    }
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
        match (&wording, self.dialog_return.is_some()) {
            (Some(wording), false) => self.enter_dialog(wording.field, window, cx),
            (None, true) => {
                if let Some(back) = self.dialog_return.take() {
                    back.focus(window, cx);
                }
            }
            _ => {}
        }
        wording.map(|wording| self.draw(wording, cx))
    }

    fn wording(&self, cx: &Context<Self>) -> Option<Wording> {
        if let Some(question) = &self.question {
            return Some(question.wording());
        }
        let waiting = self.transfers.read(cx).awaiting_direct();
        let names: Vec<String> = waiting.into_iter().map(|(_, name)| name).collect();
        (!names.is_empty()).then(|| {
            let title = strings::direct_title(&names);
            Wording::danger(title, strings::DIRECT_BODY, strings::WRITE_DIRECTLY)
        })
    }

    fn enter_dialog(&mut self, field: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog_return = window
            .focused(cx)
            .or_else(|| Some(self.dialog_focus.clone()));
        let typed = self.question.as_ref().map(Question::typed);
        let (name, focus) = (self.name.clone(), self.dialog_focus.clone());
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| {
            if !field {
                return focus.focus(window, cx);
            }
            name.update(cx, |state, cx| {
                state.set_value(typed.unwrap_or_default(), window, cx);
            });
            name.focus_handle(cx).focus(window, cx);
        });
    }

    fn draw(&self, wording: Wording, cx: &mut Context<Self>) -> AnyElement {
        let colors = theme::current(cx).colors.clone();
        let text =
            |text: &'static str, color| div().text_color(color).child(text).into_any_element();
        let mut body = Vec::new();
        body.extend(wording.body.map(|body| text(body, colors.muted)));
        if wording.field {
            let field = TextField::new("new-name", strings::NEW_NAME, &self.name);
            body.push(field.into_any_element());
        }
        body.extend(wording.error.map(|error| text(error, colors.bad)));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)));
        let (label, kind) = wording.confirm;
        let confirm = ActionButton::new("dialog-confirm", label, kind)
            .on_click(cx.listener(|this, _, _, cx| this.confirm(cx)));
        let view = cx.entity();
        let mut dialog = Dialog::new(wording.title, &self.dialog_focus, move |_, cx| {
            view.update(cx, Files::cancel);
        });
        for block in body {
            dialog = dialog.child(block);
        }
        dialog.buttons([confirm, cancel]).into_any_element()
    }

    pub(super) fn confirm(&mut self, cx: &mut Context<Self>) {
        match self.question.take() {
            Some(Question::Delete {
                folder, entries, ..
            }) => self.delete(folder, entries, cx),
            Some(Question::Rename { folder, from, .. }) => self.rename(folder, from, cx),
            Some(Question::NewFolder { folder, .. }) => self.create(folder, cx),
            Some(Question::Overwrite { plan, .. }) => self.start(plan, cx),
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

    fn answer_direct(&mut self, allow: bool, cx: &mut Context<Self>) {
        self.transfers.update(cx, |transfers, cx| {
            let ids: Vec<u64> = transfers
                .awaiting_direct()
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            transfers.answer_direct(&ids, allow, cx);
        });
    }
}

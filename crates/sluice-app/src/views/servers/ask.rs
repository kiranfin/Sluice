//! The questions on top of the dialog.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div,
};
use sluice_core::{ServerId, reached_through};

use super::Servers;
use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    strings, theme,
};

/// Where the user wants to go.
#[derive(Debug, Clone)]
pub(super) enum Next {
    /// To another server in the list, or to an empty form.
    Show(Option<ServerId>),
    /// To a duplicate of a saved server.
    Copy(ServerId),
    /// Out of the dialog.
    Close,
}

/// What the user has to decide or be told.
#[derive(Debug, Clone)]
pub(super) enum Ask {
    /// Whether the server in the form is really to be removed.
    Remove,
    /// What happens to changes that are not saved.
    Unsaved(Next),
    /// Why there is nothing to take from `FileZilla`.
    NothingToImport,
}

impl Servers {
    pub(super) fn put_question(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        self.ask = Some(ask);
        self.ask_focus.focus(window, cx);
        cx.notify();
    }

    /// Closes whatever lies on top of the dialog and gives it the keyboard back.
    pub(super) fn close_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ask = None;
        self.picking = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn cancel_button(cx: &mut Context<Self>) -> ActionButton {
        ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close_question(window, cx)))
    }

    /// The dialog that says `title` and `text` over the list of servers.
    fn asking(
        &self,
        title: String,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            view.update(cx, |this, cx| this.close_question(window, cx));
        };
        let text = div().text_color(muted).child(text.into());
        Dialog::new(title, &self.ask_focus, cancel).child(text)
    }

    pub(super) fn question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(import) = self.import_dialog(cx) {
            return Some(import);
        }
        let dialog = match self.ask.clone()? {
            Ask::Remove => self.remove_question(cx)?,
            Ask::Unsaved(next) => self.unsaved_question(next, cx),
            Ask::NothingToImport => self.nothing_to_import(cx),
        };
        Some(dialog.into_any_element())
    }

    fn remove_question(&self, cx: &mut Context<Self>) -> Option<Dialog> {
        let id = self.form.editing.as_ref()?;
        let catalog = self.catalog.read(cx);
        let name = catalog.server(id)?.name.clone();
        let behind = reached_through(catalog.servers(), id);
        let behind: Vec<&str> = behind.iter().map(|server| server.name.as_str()).collect();
        let used = (!behind.is_empty()).then(|| strings::used_as_jump_host(&behind));
        let confirm = ActionButton::new("dialog-confirm", strings::REMOVE, ButtonKind::Danger)
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_question(window, cx);
                this.remove(window, cx);
            }));
        let title = strings::remove_title(&name);
        let dialog = match used {
            Some(used) => {
                let muted = theme::current(cx).colors.muted;
                let rest = div().text_color(muted).child(strings::REMOVE_BODY);
                self.asking(title, used, cx).child(rest)
            }
            None => self.asking(title, strings::REMOVE_BODY, cx),
        };
        Some(dialog.buttons([confirm, Self::cancel_button(cx)]))
    }

    fn unsaved_question(&self, next: Next, cx: &mut Context<Self>) -> Dialog {
        let saved = self.form.editing.as_ref();
        let name = saved.and_then(|id| self.catalog.read(cx).server(id));
        let title = strings::unsaved_title(name.map(|server| server.name.as_str()));
        let after_save = next.clone();
        let save = ActionButton::new("dialog-confirm", strings::SAVE, ButtonKind::Primary)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.close_question(window, cx);
                // An incomplete form stays, and says what is missing.
                if this.save(window, cx).is_some() {
                    this.proceed(after_save.clone(), window, cx);
                }
            }));
        let discard = ActionButton::new(
            "dialog-discard",
            strings::DISCARD,
            ButtonKind::SecondaryDanger,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.close_question(window, cx);
            this.proceed(next.clone(), window, cx);
        }));
        self.asking(title, strings::UNSAVED_BODY, cx).buttons([
            save,
            discard,
            Self::cancel_button(cx),
        ])
    }

    fn nothing_to_import(&self, cx: &mut Context<Self>) -> Dialog {
        let why = if self.filezilla_failed {
            strings::IMPORT_FAILED
        } else if self.filezilla.is_empty() {
            strings::NONE_IN_FILEZILLA
        } else {
            strings::ALL_IMPORTED
        };
        let fine = ActionButton::new("dialog-confirm", strings::OK, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.close_question(window, cx)));
        self.asking(strings::NOTHING_TO_IMPORT.to_owned(), why, cx)
            .buttons([fine])
    }
}

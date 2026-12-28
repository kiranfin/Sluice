//! What `sudo` needs from the user: its password, or the word that it cannot be used.

mod look;

use std::sync::Arc;

use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div,
};
use secrecy::SecretString;
use sluice_core::{RemotePath, ServerId};

use crate::{
    components::{FieldEvent, FieldState, field_state},
    model::{Catalog, EditState, Edits, LogState, Logs, RootJob, SudoAsk, SudoProblem},
};

/// The user wants to go on in the terminal instead.
pub(crate) struct TerminalWanted {
    pub(crate) server: ServerId,
    /// The folder of the file.
    pub(crate) folder: RemotePath,
}

pub(crate) struct SudoDialog {
    catalog: Entity<Catalog>,
    edits: Entity<Edits>,
    logs: Entity<Logs>,
    /// What waits, the oldest first.
    waiting: Vec<SudoAsk>,
    field: Entity<FieldState>,
    focus: FocusHandle,
    /// The dialog takes the keyboard when it is drawn next.
    wants_keyboard: bool,
    /// Where the keyboard goes back to.
    back: Option<FocusHandle>,
    _subscriptions: [Subscription; 3],
}

impl EventEmitter<TerminalWanted> for SudoDialog {}

impl SudoDialog {
    pub(crate) fn new(
        catalog: Entity<Catalog>,
        edits: Entity<Edits>,
        logs: Entity<Logs>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = field_state("", true, window, cx);
        let subscriptions = [
            cx.subscribe(&edits, |this, _, ask: &SudoAsk, cx| {
                this.wait(ask.clone(), cx);
            }),
            cx.subscribe(&logs, |this, _, ask: &SudoAsk, cx| {
                this.wait(ask.clone(), cx);
            }),
            cx.subscribe_in(&field, window, |this, _, event, window, cx| {
                if matches!(event, FieldEvent::PressEnter { .. }) {
                    this.submit(window, cx);
                }
            }),
        ];
        Self {
            catalog,
            edits,
            logs,
            waiting: Vec::new(),
            field,
            focus: cx.focus_handle(),
            wants_keyboard: false,
            back: None,
            _subscriptions: subscriptions,
        }
    }

    /// Whether it is on screen, above the other questions.
    pub(crate) fn is_open(&self, cx: &App) -> bool {
        self.waiting.iter().any(|ask| self.still_waits(ask, cx))
    }

    fn wait(&mut self, ask: SudoAsk, cx: &mut Context<Self>) {
        if self.waiting.is_empty() {
            self.wants_keyboard = true;
        }
        self.waiting.retain(|other| other.job != ask.job);
        self.waiting.push(ask);
        cx.notify();
    }

    /// What has been closed or gone on in the meantime waits for nothing.
    fn still_waits(&self, ask: &SudoAsk, cx: &App) -> bool {
        match ask.job {
            RootJob::Edit(id) => {
                let edit = self.edits.read(cx).item(id);
                edit.is_some_and(|edit| edit.state == EditState::AwaitsRoot)
            }
            RootJob::Log(id) => {
                let log = self.logs.read(cx).get(id);
                log.is_some_and(|log| log.state == LogState::AwaitsRoot)
            }
        }
    }

    /// The oldest one and everything that waits for the same answer.
    fn answered(&mut self) -> Vec<SudoAsk> {
        let Some(first) = self.waiting.first().cloned() else {
            return Vec::new();
        };
        let same = |ask: &SudoAsk| {
            Arc::ptr_eq(&ask.files, &first.files)
                && matches!(ask.problem, SudoProblem::Password { .. })
                && matches!(first.problem, SudoProblem::Password { .. })
        };
        let (mut answered, rest): (Vec<_>, Vec<_>) =
            self.waiting.drain(..).partition(|ask| same(ask));
        if answered.is_empty() {
            let mut rest = rest.into_iter();
            answered.extend(rest.next());
            self.waiting.extend(rest);
        } else {
            self.waiting = rest;
        }
        self.wants_keyboard = !self.waiting.is_empty();
        answered
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).value().to_string();
        let Some(first) = self.waiting.first() else {
            return;
        };
        let asked = matches!(first.problem, SudoProblem::Password { .. });
        if !asked || typed.is_empty() {
            return;
        }
        // A line break cannot be typed into the field, so it is always taken.
        first.files.root_password(Some(SecretString::from(typed)));
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        for ask in self.answered() {
            match ask.job {
                RootJob::Edit(id) => self.edits.update(cx, |edits, cx| edits.use_root(id, cx)),
                RootJob::Log(id) => self
                    .logs
                    .update(cx, |logs, cx| logs.follow_as_root(id, ask.files, cx)),
            }
        }
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        for ask in self.answered() {
            // A log stays as it is, with the button to try again.
            if let RootJob::Edit(id) = ask.job {
                self.edits
                    .update(cx, |edits, cx| edits.decline_root(id, cx));
            }
        }
        cx.notify();
    }

    fn give_way_to_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ask) = self.waiting.first() else {
            return;
        };
        let path = match ask.job {
            RootJob::Edit(id) => self.edits.read(cx).item(id).map(|edit| {
                // An editor without a text would only hide the terminal.
                (edit.remote.clone(), (!edit.has_arrived()).then_some(id))
            }),
            RootJob::Log(id) => self
                .logs
                .read(cx)
                .get(id)
                .map(|log| (log.path.clone(), None)),
        };
        let server = ask.server.clone();
        self.cancel(window, cx);
        let Some((path, empty)) = path else {
            return;
        };
        if let Some(id) = empty {
            self.edits.update(cx, |edits, cx| edits.finish(id, cx));
        }
        let folder = path.parent().unwrap_or_else(RemotePath::root);
        cx.emit(TerminalWanted { server, folder });
    }

    /// Moves the keyboard into the dialog and back.
    fn follow_keyboard(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !open {
            if let Some(back) = self.back.take() {
                back.focus(window, cx);
            }
            return;
        }
        if !std::mem::take(&mut self.wants_keyboard) {
            return;
        }
        if self.back.is_none() {
            self.back = window.focused(cx);
        }
        let field = self.field.focus_handle(cx);
        let asks = matches!(
            self.waiting.first().map(|ask| ask.problem),
            Some(SudoProblem::Password { .. })
        );
        let focus = if asks { field } else { self.focus.clone() };
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }
}

impl Render for SudoDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut waiting = std::mem::take(&mut self.waiting);
        waiting.retain(|ask| self.still_waits(ask, cx));
        self.waiting = waiting;
        let first = self.waiting.first().cloned();
        self.follow_keyboard(first.is_some(), window, cx);
        match first {
            Some(ask) => div().absolute().inset_0().child(self.draw(&ask, cx)),
            None => div(),
        }
    }
}

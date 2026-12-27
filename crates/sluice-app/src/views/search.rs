//! The search of Ctrl+K over the files of the two folders on screen, the servers and the
//! commands. What is chosen is left to the window.

use gpui_kit::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable as _, IntoElement,
    Keystroke, ParentElement as _, Render, ScrollHandle, SharedString, Styled as _, Subscription,
    Window, div,
};
use sluice_core::{Bookmark, FileKind, ServerCommand, ServerIcon, ServerId, search_either};

use super::{
    files::{Command, Side},
    keys::Action,
};
use crate::{
    components::{
        ActionButton, ButtonKind, Dialog, FieldEvent, FieldState, Hit, TextField, field_state,
        file_icon, hit_list, icon, server_icon,
    },
    strings, theme,
};

const WIDTH: f32 = 480.;
/// More than anybody reads through.
const LIMIT: usize = 40;

/// What a hit leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    File(Side, String),
    Mark(Bookmark),
    Server(ServerId),
    Command(Command),
    ServerCommand(ServerCommand),
    Action(Action),
    /// Opening the selected file in another program, which has no command of its own.
    EditOutside,
}

/// The picture in front of a hit.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Picture {
    File(FileKind),
    Server(ServerIcon, u8),
    Tool(&'static str),
}

/// Something that can be found.
pub(crate) struct Candidate {
    pub(crate) label: SharedString,
    /// Another name it is found by, which is not shown; empty without one.
    pub(crate) also: &'static str,
    pub(crate) place: SharedString,
    pub(crate) picture: Picture,
    pub(crate) target: Target,
}

/// The user chose a hit; the dialog is closed by then.
pub(crate) struct Picked(pub(crate) Target);

struct Open {
    candidates: Vec<Candidate>,
    /// Positions of the candidates that fit what is typed, the best first.
    found: Vec<usize>,
    chosen: usize,
}

/// The search dialog of the window.
pub(crate) struct SearchDialog {
    open: Option<Open>,
    field: Entity<FieldState>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
    _typed: Subscription,
}

impl EventEmitter<Picked> for SearchDialog {}

impl SearchDialog {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = field_state(strings::SEARCH_HINT, false, window, cx);
        let typed = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, FieldEvent::Change) {
                this.filter(cx);
            }
        });
        Self {
            open: None,
            field,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            back: None,
            _typed: typed,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Opens with everything that can be found right now.
    pub(crate) fn show(
        &mut self,
        candidates: Vec<Candidate>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.back = window.focused(cx);
        self.open = Some(Open {
            candidates,
            found: Vec::new(),
            chosen: 0,
        });
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.filter(cx);
        let field = self.field.focus_handle(cx);
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| field.focus(window, cx));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = None;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let query = self.field.read(cx).value();
        if let Some(open) = &mut self.open {
            let names = open.candidates.iter();
            let names = names.map(|one| [one.label.as_ref(), one.also]);
            open.found = search_either(&query, names, LIMIT);
            open.chosen = 0;
            self.scroll.scroll_to_item(0);
        }
        cx.notify();
    }

    /// The arrows and Enter, before the field gets them. Returns whether it took the key.
    pub(crate) fn take_key(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        let count = open.found.len();
        match stroke.key.as_str() {
            "down" => open.chosen = (open.chosen + 1).min(count.saturating_sub(1)),
            "up" => open.chosen = open.chosen.saturating_sub(1),
            "enter" => {
                let chosen = open.chosen;
                self.pick(chosen, window, cx);
                return true;
            }
            _ => return false,
        }
        self.scroll.scroll_to_item(open.chosen);
        cx.notify();
        true
    }

    fn pick(&mut self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.open.as_ref().and_then(|open| {
            let at = *open.found.get(line)?;
            Some(open.candidates.get(at)?.target.clone())
        });
        if let Some(target) = target {
            self.close(window, cx);
            cx.emit(Picked(target));
        }
    }

    fn hits(open: &Open, cx: &App) -> Vec<Hit> {
        let muted = theme::current(cx).colors.muted;
        let candidates = open.found.iter().filter_map(|&at| open.candidates.get(at));
        candidates
            .map(|one| Hit {
                icon: match one.picture {
                    Picture::File(kind) => file_icon(kind, cx),
                    Picture::Server(picture, color) => server_icon(picture, color, cx),
                    Picture::Tool(name) => icon(name, muted),
                },
                label: one.label.clone(),
                place: one.place.clone(),
            })
            .collect()
    }

    fn dialog(&self, open: &Open, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let cancel = view.clone();
        let hits = hit_list(
            Self::hits(open, cx),
            open.chosen,
            &self.scroll,
            strings::SEARCH_EMPTY.get(),
            move |line, window, cx| view.update(cx, |this, cx| this.pick(line, window, cx)),
            cx,
        );
        let field = TextField::new("search-field", strings::SEARCH, &self.field).bare();
        let close = ActionButton::new("search-close", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        Dialog::new(strings::SEARCH, &self.focus, move |window, cx| {
            cancel.update(cx, |this, cx| this.close(window, cx));
        })
        .width(WIDTH)
        .child(field)
        .child(hits)
        .buttons([close])
        .into_any_element()
    }
}

impl Render for SearchDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.open.as_ref().map(|open| self.dialog(open, cx));
        div().absolute().inset_0().children(dialog)
    }
}

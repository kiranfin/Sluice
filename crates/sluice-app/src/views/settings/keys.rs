//! The page of the shortcuts: click on keys, press others.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, Keystroke,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use sluice_core::{Binding, Chord, Shortcuts, Unusable};

use super::SettingsDialog;
use crate::{
    components::{ActionButton, ButtonKind, KeyState, key_row},
    strings, theme,
    views::{
        files::Command,
        keys::{self, Action, TerminalKey},
    },
};

/// Something whose keys can be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bound {
    Window(Action),
    Files(Command),
}

impl Bound {
    /// The file commands whose keys can be changed, in the order of the page.
    fn files() -> impl Iterator<Item = Self> {
        Command::ALL
            .into_iter()
            .filter(|command| !command.has_fixed_keys())
            .map(Self::Files)
    }

    /// The window actions, which follow them.
    fn window() -> impl Iterator<Item = Self> {
        Action::ALL.into_iter().map(Self::Window)
    }

    fn binding(self) -> Binding {
        match self {
            Self::Window(action) => action.binding(),
            Self::Files(command) => command.binding(),
        }
    }

    fn label(self) -> SharedString {
        let label = match self {
            Self::Window(action) => action.label(),
            Self::Files(command) => command.label(),
        };
        label.get().trim_end_matches(" …").into()
    }
}

/// What the page is waiting for and what it has to say.
#[derive(Default)]
pub(super) struct Listening {
    /// Whose keys are pressed next.
    pub(super) to: Option<Bound>,
    /// What the last change did or why it did nothing.
    note: Option<SharedString>,
}

/// Every binding there is, the fixed ones included, so that none is taken twice.
fn bindings() -> Vec<Binding> {
    let window = Action::ALL.into_iter().map(Action::binding);
    window
        .chain(Command::ALL.into_iter().map(Command::binding))
        .collect()
}

/// The keys that cannot be changed, for the overview.
fn fixed(cx: &App) -> impl Iterator<Item = (SharedString, SharedString)> {
    let files = Command::ALL
        .into_iter()
        .filter(|command| command.has_fixed_keys())
        .filter_map(|command| Some((command.label().into(), command.written(cx)?)));
    let terminal = TerminalKey::ALL.into_iter().map(|key| {
        (
            strings::in_terminal(key.label().get()),
            keys::label(&key.keys()),
        )
    });
    files.chain(terminal)
}

impl SettingsDialog {
    /// The key that was pressed while the page waits for one.
    pub(crate) fn capture(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(bound) = self.listening.to else {
            return;
        };
        let held = stroke.modifiers;
        match stroke.key.as_str() {
            "backspace" if !held.control && !held.shift => self.assign(bound, None, cx),
            _ if held.alt || held.platform => {
                self.listening.note = Some(strings::KEYS_WITHOUT_ALT.into());
            }
            key => {
                let chord = Chord::pressed(key, held.control, held.shift);
                self.assign(bound, Some(chord), cx);
            }
        }
        cx.notify();
    }

    fn assign(&mut self, bound: Bound, chord: Option<Chord>, cx: &mut Context<Self>) {
        let mut shortcuts = self.catalog.read(cx).settings().shortcuts.clone();
        match shortcuts.assign(&bound.binding(), chord, &bindings()) {
            Ok(losers) => {
                let names = Bound::files()
                    .chain(Bound::window())
                    .filter(|one| losers.contains(&one.binding().id))
                    .map(Bound::label)
                    .collect::<Vec<_>>();
                self.listening = Listening {
                    to: None,
                    note: (!names.is_empty())
                        .then(|| strings::keys_taken(&names.join(", ")).into()),
                };
                self.change(|settings| settings.shortcuts.clone_from(&shortcuts), cx);
            }
            Err(why) => {
                let note = match why {
                    Unusable::Fixed => strings::KEYS_FIXED,
                    Unusable::NeedsControl => strings::KEYS_NEED_CONTROL,
                };
                self.listening.note = Some(note.into());
            }
        }
    }

    fn key_line(&self, index: usize, bound: Bound, cx: &mut Context<Self>) -> AnyElement {
        let state = if self.listening.to == Some(bound) {
            KeyState::Listening(strings::PRESS_KEYS.into())
        } else {
            match keys::keys_of(&bound.binding(), cx) {
                Some(chord) => KeyState::Set(keys::label(&chord)),
                None => KeyState::Unset(strings::NO_KEYS.into()),
            }
        };
        let click = cx.listener(move |this, _, _, cx| {
            // Enter and space also press the button that waits, and must not reset it.
            if this.listening.to == Some(bound) {
                return;
            }
            this.listening = Listening {
                to: Some(bound),
                note: None,
            };
            cx.notify();
        });
        key_row(("key", index), bound.label(), state, click, cx)
    }

    /// Every line of the list: the files, the window and what cannot be changed.
    fn key_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let muted = theme::current(cx).colors.muted;
        let heading = |text: &'static str| {
            div()
                .flex_shrink_0()
                .pt(px(6.))
                .pb(px(2.))
                .text_size(px(12.))
                .text_color(muted)
                .child(text)
                .into_any_element()
        };
        let mut lines = vec![heading(strings::KEYS_FOR_FILES.get())];
        let mut index = 0;
        let groups = [
            (None, Bound::files().collect::<Vec<_>>()),
            (
                Some(strings::KEYS_FOR_WINDOW.get()),
                Bound::window().collect(),
            ),
        ];
        for (title, group) in groups {
            lines.extend(title.map(heading));
            for bound in group {
                lines.push(self.key_line(index, bound, cx));
                index += 1;
            }
        }
        lines.push(heading(strings::KEYS_THAT_STAY.get()));
        let others: Vec<_> = fixed(cx).collect();
        for (index, (label, keys)) in others.into_iter().enumerate() {
            let (id, state) = (("fixed-key", index), KeyState::Fixed(keys));
            lines.push(key_row(id, label, state, |_, _, _| {}, cx));
        }
        lines
    }

    pub(super) fn keys(&self, cx: &mut Context<Self>) -> AnyElement {
        let list = div()
            .id("key-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pr(px(10.))
            .flex()
            .flex_col()
            .children(self.key_lines(cx));
        let theme = theme::current(cx);
        let (muted, bad) = (theme.colors.muted, theme.colors.bad);
        let refused = self.listening.to.is_some() && self.listening.note.is_some();
        let note = self.listening.note.clone();
        let note = note.unwrap_or_else(|| strings::KEYS_NOTE.into());
        let changed = !self.catalog.read(cx).settings().shortcuts.is_default();
        let reset = ActionButton::new("keys-reset", strings::KEYS_RESET, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| {
                this.listening = Listening::default();
                this.change(|settings| settings.shortcuts = Shortcuts::default(), cx);
            }));
        let footer = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .text_color(if refused { bad } else { muted })
                    .child(note),
            )
            .when(changed, |this| this.child(reset));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(list)
            .child(footer)
            .into_any_element()
    }
}

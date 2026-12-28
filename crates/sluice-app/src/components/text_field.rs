//! A single line input, and the rows of a form.

use super::text_menu::field_menu;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::input::{Input, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use super::{said::said, surfaces::MONO};
use crate::{
    strings::{Spoken, Text},
    theme,
};

/// Width of the labels of a form, so that all fields start in one line.
pub(super) const LABEL_WIDTH: f32 = 138.;

/// The content and cursor of a field. Views own one per field.
pub type FieldState = InputState;
/// What a field reports, for example the Enter key.
pub use gpui_kit::component::input::InputEvent as FieldEvent;

/// What a field shows while it is empty.
pub enum Hint {
    /// Stays as it is: an example, a number, or a hint the view sets itself.
    Fixed(SharedString),
    /// Follows the language.
    Told(Text),
}

impl From<Text> for Hint {
    fn from(text: Text) -> Self {
        Self::Told(text)
    }
}

impl From<&'static str> for Hint {
    fn from(text: &'static str) -> Self {
        Self::Fixed(text.into())
    }
}

impl From<String> for Hint {
    fn from(text: String) -> Self {
        Self::Fixed(text.into())
    }
}

/// A new empty field with a greyed out `hint`; `masked` hides what is typed.
pub fn field_state<T: 'static>(
    hint: impl Into<Hint>,
    masked: bool,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<FieldState> {
    let hint = hint.into();
    cx.new(|cx| {
        let shown = match hint {
            Hint::Fixed(text) => text,
            Hint::Told(text) => {
                follow(text, window, cx);
                text.into()
            }
        };
        InputState::new(window, cx)
            .placeholder(shown)
            .masked(masked)
    })
}

/// Says the hint anew whenever the language changes.
fn follow(hint: Text, window: &Window, cx: &mut Context<InputState>) {
    cx.observe_global_in::<Spoken>(window, move |field, window, cx| {
        field.set_placeholder(hint.get(), window, cx);
    })
    .detach();
}

/// Where the label of a field goes.
#[derive(Clone, Copy)]
enum Label {
    Above,
    Left,
    /// The row around the field already says what it is.
    None,
}

/// A label, the field and optionally a note below.
#[derive(IntoElement)]
pub struct TextField {
    id: &'static str,
    label: SharedString,
    state: Entity<FieldState>,
    note: Option<SharedString>,
    place: Label,
    wrong: bool,
    mono: bool,
}

impl TextField {
    /// `id` names the field for tests and scripts.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        state: &Entity<FieldState>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            state: state.clone(),
            note: None,
            place: Label::Above,
            wrong: false,
            mono: false,
        }
    }

    /// Marks what is in it as something that cannot be used.
    #[must_use]
    pub fn wrong(mut self, wrong: bool) -> Self {
        self.wrong = wrong;
        self
    }

    /// The letters of a terminal, for what a shell reads.
    #[must_use]
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// What the field is called.
    #[must_use]
    pub fn label(&self) -> SharedString {
        self.label.clone()
    }

    /// A short explanation below the field.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The label on the left, as a line of a form.
    #[must_use]
    pub fn in_row(mut self) -> Self {
        self.place = Label::Left;
        self
    }

    /// Only the field, for rows that hold more than one thing.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.place = Label::None;
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let focused = gpui_kit::Focusable::focus_handle(self.state.read(cx), cx).is_focused(window);
        let input = div()
            .id(self.id)
            .w_full()
            .h(px(32.))
            .px(px(2.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .border_1()
            .border_color(match (self.wrong, focused) {
                (true, _) => c.bad,
                (false, true) => c.accent,
                (false, false) => c.line,
            })
            .bg(c.bg)
            .when(self.mono, |this| this.font_family(MONO))
            .child(
                Input::new(&self.state)
                    .aria_label(self.label.clone())
                    .context_menu(field_menu(&self.state))
                    .appearance(false),
            );
        match self.place {
            Label::None => input.into_any_element(),
            Label::Left => {
                let row = form_row(self.label, input);
                with_note(row, self.note, cx)
            }
            Label::Above => {
                let field = div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap(px(5.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.label))
                    .child(input);
                field
                    .when_some(self.note, |this, note| this.child(quiet(note, cx)))
                    .into_any_element()
            }
        }
    }
}

fn quiet(note: SharedString, cx: &App) -> impl IntoElement + use<> {
    let muted = theme::current(cx).colors.muted;
    said(note).text_size(px(12.)).text_color(muted)
}

/// One line of a form: `label` on the left, `content` in the column of the fields.
pub fn form_row(label: impl Into<SharedString>, content: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(12.))
        .child(div().w(px(LABEL_WIDTH)).flex_shrink_0().child(label.into()))
        .child(div().flex_1().min_w_0().child(content))
        .into_any_element()
}

/// A line of a form whose content may take several lines; the label stays beside the first.
pub fn form_block(label: impl Into<SharedString>, content: impl IntoElement) -> AnyElement {
    let label = div()
        .w(px(LABEL_WIDTH))
        .h(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(label.into());
    div()
        .flex()
        .flex_shrink_0()
        .items_start()
        .gap(px(12.))
        .child(label)
        .child(div().flex_1().min_w_0().child(content))
        .into_any_element()
}

/// `row` with an explanation below its field.
fn with_note(row: AnyElement, note: Option<SharedString>, cx: &App) -> AnyElement {
    let Some(note) = note else {
        return row;
    };
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(4.))
        .child(row)
        .child(div().pl(px(LABEL_WIDTH + 12.)).child(quiet(note, cx)))
        .into_any_element()
}

/// A path chosen in a file dialog, looking like a field that cannot be typed into.
pub fn path_box(path: Option<String>, hint: &'static str, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let empty = path.is_none();
    div()
        .flex_1()
        .min_w_0()
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(c.line)
        .bg(c.bg)
        .child(
            div()
                .truncate()
                .when(empty, |this| this.text_color(c.muted))
                .child(path.unwrap_or_else(|| hint.to_owned())),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests;

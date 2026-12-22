//! A labelled single line input.

use gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::input::{Input, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme;

/// The content and cursor of a field. Views own one per field.
pub type FieldState = InputState;
/// What a field reports, for example the Enter key.
pub use gpui_kit::component::input::InputEvent as FieldEvent;

/// A new empty field with a greyed out `hint`; `masked` hides what is typed.
pub fn field_state<T: 'static>(
    hint: &'static str,
    masked: bool,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<FieldState> {
    cx.new(|cx| InputState::new(window, cx).placeholder(hint).masked(masked))
}

/// A label, the field and optionally a note below.
#[derive(IntoElement)]
pub struct TextField {
    id: &'static str,
    label: SharedString,
    state: Entity<FieldState>,
    note: Option<SharedString>,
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
        }
    }

    /// A short explanation below the field.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let focused = gpui_kit::Focusable::focus_handle(self.state.read(cx), cx).is_focused(window);
        let input = div()
            .id(self.id)
            .h(px(44.))
            .px(px(5.))
            .flex()
            .items_center()
            .rounded(px(12.))
            .border_1()
            .border_color(if focused { c.accent } else { c.line })
            .bg(c.bg)
            .child(Input::new(&self.state).appearance(false));
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(7.))
            .child(div().font_weight(FontWeight::MEDIUM).child(self.label))
            .child(input)
            .when_some(self.note, |this, note| {
                this.child(div().text_size(px(13.)).text_color(c.muted).child(note))
            })
    }
}

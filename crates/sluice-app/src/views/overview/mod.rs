//! The overview of every key, with a field that narrows it. Keys are changed on their page
//! of the settings.

mod rows;

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    div, px,
};

use crate::{
    components::{
        ActionButton, ButtonKind, Dialog, FieldEvent, FieldState, KeyState, TextField, field_state,
        key_heading, key_row,
    },
    strings, theme,
};

const WIDTH: f32 = 520.;
/// The list keeps its height, so that the card does not jump while it is narrowed.
const HEIGHT: f32 = 420.;

/// The user wants to change keys; the overview is closed by then.
pub(crate) struct ChangeKeys;

/// The overview of the window.
pub(crate) struct Overview {
    open: bool,
    field: Entity<FieldState>,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
    _typed: Subscription,
}

impl EventEmitter<ChangeKeys> for Overview {}

impl Overview {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = field_state(strings::OVERVIEW_FILTER, false, window, cx);
        let typed = cx.subscribe(&field, |_, _, event, cx| {
            if matches!(event, FieldEvent::Change) {
                cx.notify();
            }
        });
        Self {
            open: false,
            field,
            focus: cx.focus_handle(),
            back: None,
            _typed: typed,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            return;
        }
        self.open = true;
        self.back = window.focused(cx);
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        let focus = self.focus.clone();
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let filter = self.field.read(cx).value();
        let groups = rows::groups(&filter, cx);
        let mut lines: Vec<AnyElement> = Vec::new();
        let mut index = 0_usize;
        for (title, group) in groups {
            lines.push(key_heading(title, cx));
            for (does, keys) in group {
                let id = ("overview-key", index);
                let state = KeyState::Fixed(keys);
                lines.push(key_row(id, does, state, |_, _, _| {}, cx));
                index += 1;
            }
        }
        if lines.is_empty() {
            let muted = theme::current(cx).colors.muted;
            let empty = div().text_color(muted).child(strings::OVERVIEW_EMPTY);
            lines.push(empty.into_any_element());
        }
        div()
            .id("overview-list")
            .h(px(HEIGHT))
            .overflow_y_scroll()
            .pr(px(10.))
            .flex()
            .flex_col()
            .children(lines)
            .into_any_element()
    }

    fn dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let change = ActionButton::new(
            "overview-change",
            strings::OVERVIEW_CHANGE,
            ButtonKind::Secondary,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.close(window, cx);
            cx.emit(ChangeKeys);
        }));
        let close = ActionButton::new("overview-close", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        Dialog::new(strings::OVERVIEW, &self.focus, move |window, cx| {
            view.update(cx, |this, cx| this.close(window, cx));
        })
        .width(WIDTH)
        .child(TextField::new("overview-filter", strings::OVERVIEW_FILTER, &self.field).bare())
        .child(self.list(cx))
        .buttons([change, close])
        .into_any_element()
    }
}

impl Render for Overview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.open.then(|| self.dialog(cx));
        div().absolute().inset_0().children(dialog)
    }
}

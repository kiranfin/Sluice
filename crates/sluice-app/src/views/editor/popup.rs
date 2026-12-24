//! What opens above the line below the text: the field for going to a line and the list of
//! file types.

use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Pixels, Point, Styled as _, Subscription, Window, base::TestSupportExt as _,
    base::input::RopeExt as _, component::input::Position, deferred, div, px,
};
use sluice_core::Language;

use super::EditorView;
use crate::{
    components::{
        ActionButton, ButtonKind, FieldEvent, FieldState, MenuItem, MenuLine, OpenMenu, TextField,
        field_state, floating,
    },
    strings,
};

const JUMP_WIDTH: f32 = 240.;
/// How far above the bottom of its button the field for the line ends.
const JUMP_RISE: f32 = 34.;
/// The list of file types is long; more of it would cover the text.
const TYPES_HEIGHT: f32 = 340.;

/// At most one of them is open.
pub(super) enum Popup {
    /// Going to a line.
    Line {
        field: Entity<FieldState>,
        _entered: Subscription,
    },
    /// Choosing the file type.
    Types(OpenMenu),
}

impl EditorView {
    pub(super) fn open_jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(code) = self.open.as_ref().and_then(|open| open.code.as_ref()) else {
            return;
        };
        let lines = code.state.read(cx).text().lines_len();
        let field = field_state(strings::line_range(lines), false, window, cx);
        let entered = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            if matches!(event, FieldEvent::PressEnter { .. }) {
                this.jump(window, cx);
            }
        });
        let typed = field.clone();
        window.defer(cx, move |window, cx| {
            typed.update(cx, |field, cx| field.focus(window, cx));
        });
        if let Some(open) = &mut self.open {
            open.popup = Some(Popup::Line {
                field,
                _entered: entered,
            });
        }
        cx.notify();
    }

    /// Puts the cursor at the start of the typed line, or of the last one.
    fn jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let (Some(Popup::Line { field, .. }), Some(code)) = (&open.popup, &open.code) else {
            return;
        };
        // Anything but a number leaves the field open.
        let Ok(line) = field.read(cx).value().trim().parse::<usize>() else {
            return;
        };
        let state = code.state.clone();
        let last = state.read(cx).text().lines_len();
        let line = u32::try_from(line.clamp(1, last) - 1).unwrap_or(u32::MAX);
        self.close_popup(cx);
        state.update(cx, |state, cx| {
            state.set_cursor_position(Position::new(line, 0), window, cx);
        });
    }

    /// Lists the file types above `position`, with the one of the text marked.
    pub(super) fn open_types(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let code = self.open.as_ref().and_then(|open| open.code.as_ref());
        let Some((current, state)) = code.and_then(|code| Some((code.language?, &code.state)))
        else {
            return;
        };
        // A closing menu gives the keyboard back to what had it when it opened.
        state
            .clone()
            .update(cx, |state, cx| state.focus(window, cx));
        let view = cx.entity();
        let lines = std::iter::once(Language::PLAIN)
            .chain(Language::colored())
            .map(|language| {
                let view = view.clone();
                let item = MenuItem::new(language.name, move |window, cx| {
                    view.update(cx, |this, cx| this.paint(language, window, cx));
                });
                MenuLine::Item(item.checked(language == current))
            })
            .collect();
        let close = |this: &mut Self, cx: &mut Context<Self>| this.close_popup(cx);
        let height = px(TYPES_HEIGHT);
        let menu = OpenMenu::above(height, lines, position, close, window, cx);
        if let Some(open) = &mut self.open {
            open.popup = Some(Popup::Types(menu));
        }
        cx.notify();
    }

    fn paint(&mut self, language: Language, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(code) = self.open.as_mut().and_then(|open| open.code.as_mut()) {
            code.paint(language, cx);
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    pub(super) fn close_popup(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = &mut self.open {
            open.popup = None;
        }
        cx.notify();
    }

    /// The field for going to a line, above the button that opens it.
    pub(super) fn jump_field(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let Some(Popup::Line { field, .. }) = self.open.as_ref()?.popup.as_ref() else {
            return None;
        };
        let go = ActionButton::new("editor-go", strings::GO_TO, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.jump(window, cx)));
        let form = floating(cx)
            .id("editor-jump")
            .test_support()
            .absolute()
            .left_0()
            .bottom(px(JUMP_RISE))
            .w(px(JUMP_WIDTH))
            .p(px(8.))
            .flex()
            .items_center()
            .gap(px(6.))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_popup(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(TextField::new("editor-line", strings::GO_TO_TIP, field).bare()),
            )
            .child(go);
        Some(deferred(form).with_priority(1).into_any_element())
    }

    /// The open list of file types.
    pub(super) fn type_menu(&self) -> Option<AnyElement> {
        match self.open.as_ref()?.popup.as_ref()? {
            Popup::Types(menu) => Some(menu.element()),
            Popup::Line { .. } => None,
        }
    }
}

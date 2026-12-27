//! The text area of the built-in editor: the kit's editor with our syntax colors.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    App, AppContext as _, Context, DispatchPhase, Entity, FontFeatures, HitboxBehavior,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, ScrollEvent,
    SharedString, Styled, Window, base::input::EditorState, canvas, component::input::Editor, div,
    prelude::FluentBuilder as _, px, relative,
};

use super::text_menu::editor_menu;
use crate::model::highlighter_factory;

/// The content, cursor and history of a code editor. Views own one per open file.
pub type CodeState = EditorState;

/// The content of a new editor. `language` is the name of a syntax or a file ending; without
/// one, or with one that is not known, the text has no colors. `wrap` breaks long lines.
pub fn code_state<T: 'static>(
    text: impl Into<SharedString>,
    language: Option<&str>,
    wrap: bool,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<CodeState> {
    let text = text.into();
    cx.new(|cx| {
        // The kit's search bar has no German texts.
        let mut state = EditorState::new(window, cx)
            .searchable(false)
            .folding(false)
            .soft_wrap(wrap)
            .default_value(text);
        // Also without a language, so that one can still be picked.
        state.set_highlighter_factory(highlighter_factory(), cx);
        state.set_highlighter(language.unwrap_or("txt").to_owned(), cx);
        state
    })
}

/// A [`CodeState`] with line numbers, filling the room it gets.
#[derive(IntoElement)]
pub struct CodeEditor {
    state: Entity<CodeState>,
    size: Option<Pixels>,
    on_zoom: Option<ZoomHandler>,
}

/// Whether larger letters are asked for, or smaller ones.
type ZoomHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

impl CodeEditor {
    /// The editor of `state`.
    #[must_use]
    pub fn new(state: &Entity<CodeState>) -> Self {
        Self {
            state: state.clone(),
            size: None,
            on_zoom: None,
        }
    }

    /// Told when Ctrl and the wheel ask for larger or smaller letters.
    #[must_use]
    pub fn on_zoom(mut self, on_zoom: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(on_zoom));
        self
    }

    /// The size of the letters; without one it is the theme's.
    #[must_use]
    pub fn text_size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }
}

/// How far the wheel is turned for one size. A touchpad reports it in many small parts.
const NOTCH: Pixels = px(20.);

/// Takes a turn of the wheel with Ctrl before the text scrolls by it.
fn zoom_wheel(on_zoom: ZoomHandler, turned: Entity<Pixels>) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || !event.modifiers.control
                    || !hitbox.should_handle_scroll(window)
                {
                    return;
                }
                cx.stop_propagation();
                let part = event.delta.pixel_delta(NOTCH).y;
                let full = turned.update(cx, |turned, _| {
                    *turned += part;
                    let full = (turned.abs() >= NOTCH).then_some(*turned > px(0.));
                    if full.is_some() {
                        *turned = px(0.);
                    }
                    full
                });
                if let Some(larger) = full {
                    on_zoom(larger, window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// Every character as it is in the file, not `<!--` or `=>` drawn as one sign.
pub(super) fn without_ligatures() -> FontFeatures {
    let off = ["calt", "liga", "clig"].map(|feature| (feature.to_owned(), 0));
    FontFeatures(Arc::new(off.into()))
}

impl RenderOnce for CodeEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let turned = window.use_keyed_state("zoom-turned", cx, |_, _| px(0.));
        let editor = Editor::new(&self.state)
            .context_menu(editor_menu(&self.state))
            .appearance(false)
            .bordered(false)
            .h(relative(1.))
            .when_some(self.size, Styled::text_size);
        div()
            .id("code-editor")
            .relative()
            .size_full()
            .font_features(without_ligatures())
            .child(editor)
            // Above the text, which keeps the mouse from everything below it.
            .children(self.on_zoom.map(|on_zoom| zoom_wheel(on_zoom, turned)))
    }
}

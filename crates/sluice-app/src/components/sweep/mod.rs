//! Pulling with the pressed button across the rows of a list, as to mark them with a frame.
//! Rows are counted from where the list is scrolled to and their one height, so that rows
//! which have scrolled out of sight count too. At its edge the list scrolls on.

mod pull;

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, DispatchPhase, ElementId, HitboxBehavior, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, RenderOnce, Rgba, Styled as _, UniformListScrollHandle, Window, canvas, div, px, quad,
    size,
};

use crate::theme;
use pull::{Pull, Shared};

/// What the pointer does while it is pulled across a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swept {
    /// It has pulled far enough to count; the keys held when it was pressed.
    Began(Modifiers),
    /// It reaches from the row it was pressed on to this one. Both can lie past the last.
    Reached {
        /// The row it was pressed on.
        from: usize,
        /// The row it is over, or the last one in sight that way.
        to: usize,
    },
    /// It was let go.
    Ended,
    /// Escape: everything is to be as it was before.
    Cancelled,
    /// It was pressed and let go without pulling, below the last row.
    Below(Modifiers),
}

type OnSweep = Rc<dyn Fn(Swept, &mut Window, &mut App)>;

/// A list whose rows the pointer can be pulled across.
#[derive(IntoElement)]
pub struct Sweep {
    id: ElementId,
    list: AnyElement,
    scroll: UniformListScrollHandle,
    count: usize,
    /// Only a press this close to the left edge starts, and no frame is drawn.
    within: Option<Pixels>,
    told: OnSweep,
}

impl Sweep {
    /// `list` shows `count` rows of the row height and scrolls by `scroll`.
    pub fn new(
        id: impl Into<ElementId>,
        list: impl IntoElement,
        (scroll, count): (&UniformListScrollHandle, usize),
        on_sweep: impl Fn(Swept, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            list: list.into_any_element(),
            scroll: scroll.clone(),
            count,
            within: None,
            told: Rc::new(on_sweep),
        }
    }

    /// Only a press within `width` of the left edge starts, such as on a column of ticks,
    /// and no frame is drawn.
    #[must_use]
    pub fn within(mut self, width: f32) -> Self {
        self.within = Some(px(width));
        self
    }
}

/// Hears the button go down and the pointer move. It lies below the list, so that what is in
/// the list hears of both first, and a drag that starts there goes ahead.
fn beneath(state: Shared, pull: Pull, within: Option<Pixels>) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds: Bounds<Pixels>, hitbox, window, _| {
            let (held, down) = (Rc::clone(&state), pull.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                let in_column = within.is_none_or(|width| event.position.x - bounds.left() < width);
                if phase == DispatchPhase::Bubble
                    && event.button == MouseButton::Left
                    && hitbox.is_hovered(window)
                    && in_column
                    && !cx.has_active_drag()
                {
                    held.borrow_mut().press(event, &down);
                }
            });
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    pull::moved(&state, &pull, event, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full()
}

/// The frame, and the button coming up. It lies above the list, so that the row under the
/// pointer is not clicked at the end of a pull.
fn above(state: Shared, pull: Pull, framed: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| {
            if framed && let Some(frame) = state.borrow().frame(&pull, bounds) {
                draw(frame, window, cx);
            }
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    pull::released(&state, &pull, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full()
}

/// How strong the color inside the frame is.
const FILL: f32 = 0.16;

fn draw(frame: Bounds<Pixels>, window: &mut Window, cx: &App) {
    let edge = theme::current(cx).colors.accent;
    let inside = Rgba { a: FILL, ..edge };
    // A frame without any height or width is still a line, so that it shows from the start.
    let shown = Bounds::new(frame.origin, frame.size.max(&size(px(1.), px(1.))));
    let style = BorderStyle::default();
    window.paint_quad(quad(shown, px(3.), inside, px(1.), edge, style));
}

impl RenderOnce for Sweep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, cx, |_, _| Shared::default());
        let state = Rc::clone(state.read(cx));
        let height = f32::from(theme::current(cx).appearance.density.row_height());
        let pull = Pull {
            scroll: self.scroll,
            row: px(height),
            count: self.count,
            told: self.told,
        };
        div()
            .relative()
            .size_full()
            .child(beneath(Rc::clone(&state), pull.clone(), self.within))
            .child(self.list)
            .child(above(state, pull, self.within.is_none()))
    }
}

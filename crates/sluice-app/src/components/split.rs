//! Two areas with a divider between them that can be dragged.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AppContext as _, Axis, DispatchPhase, Div, DragMoveEvent, Empty,
    HitboxBehavior, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, RenderOnce, Styled as _, Window,
    base::TestSupportExt as _,
    canvas,
    component::resizable::{ResizeHandle, resize_handle},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme;

/// Room between the two areas, which the divider is in the middle of.
const GAP: f32 = 8.;

type ResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type ResetHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The divider being dragged, told apart by the id of its split.
struct Divider(&'static str);

/// How small the areas of a split may get, in pixels.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The smallest and largest size of the area the divider sizes: the left or the lower.
    pub sized: (f32, f32),
    /// The smallest size of the other one.
    pub rest: f32,
}

/// Two areas side by side or one above the other. Side by side each has a share of the
/// room, so that they keep their proportion; one above the other the lower one keeps its
/// height and the upper one takes the rest.
#[derive(IntoElement)]
pub struct Split {
    id: &'static str,
    axis: Axis,
    /// The share of the left area from 0 to 1, or the height of the lower one.
    size: f32,
    limits: Limits,
    first: AnyElement,
    second: AnyElement,
    on_resize: ResizeHandler,
    on_reset: ResetHandler,
}

impl Split {
    /// `first` left of `second`, with `share` of the room for the first, from 0 to 1.
    pub fn columns(
        id: &'static str,
        share: f32,
        limits: Limits,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id,
            axis: Axis::Horizontal,
            size: share,
            limits,
            first: first.into_any_element(),
            second: second.into_any_element(),
            on_resize: Rc::new(|_, _, _| {}),
            on_reset: Rc::new(|_, _| {}),
        }
    }

    /// `top` above `bottom`, which is `height` high.
    pub fn rows(
        id: &'static str,
        height: f32,
        limits: Limits,
        top: impl IntoElement,
        bottom: impl IntoElement,
    ) -> Self {
        Self {
            axis: Axis::Vertical,
            ..Self::columns(id, height, limits, top, bottom)
        }
    }

    /// Called while the divider is dragged, with the new share of the left area or the new
    /// height of the lower one.
    #[must_use]
    pub fn on_resize(mut self, on_resize: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Rc::new(on_resize);
        self
    }

    /// Called for a double click on the divider, which asks for the size it started with.
    #[must_use]
    pub fn on_reset(mut self, on_reset: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Rc::new(on_reset);
        self
    }
}

/// An area that may get as small as `min`.
fn area(axis: Axis, min: f32) -> Div {
    let area = div().flex().flex_col();
    match axis {
        Axis::Horizontal => area.min_w(px(min)).h_full(),
        Axis::Vertical => area.min_h(px(min)).w_full(),
    }
}

/// The handle, which shows a short bar while the pointer is on it.
fn handle(id: &'static str, axis: Axis) -> ResizeHandle<Divider, Empty> {
    resize_handle::<Divider, Empty>(id, axis)
        .with_appearance(Rc::new(move |context, _, cx| {
            let color = theme::current(cx).colors.muted;
            let held = context.is_active();
            // The kit keeps the type of the state to itself; its default is "idle".
            #[allow(clippy::default_trait_access)]
            let shown = context.state() != Default::default();
            let bar = div()
                .flex_none()
                .rounded(px(3.))
                .bg(color)
                .opacity(if held { 0.9 } else { 0.4 })
                .map(|bar| match axis {
                    Axis::Horizontal => bar.w(px(3.)).h(px(40.)).ml(px(-1.)),
                    Axis::Vertical => bar.h(px(3.)).w(px(40.)).mt(px(-1.)),
                });
            let line = div().flex().flex_none().justify_center().items_center();
            let line = match axis {
                Axis::Horizontal => line.w(px(1.)).h_full(),
                Axis::Vertical => line.h(px(1.)).w_full(),
            };
            Some(line.when(shown, |line| line.child(bar)).into_any_element())
        }))
        .on_drag(Divider(id), |_, _, _, cx| cx.new(|_| Empty))
}

/// The gap with the handle in its middle.
fn divider(id: &'static str, axis: Axis, on_reset: ResetHandler) -> impl IntoElement {
    let middle = div().absolute();
    let middle = match axis {
        Axis::Horizontal => middle.left(px(GAP / 2.)).top_0().h_full().w_0(),
        Axis::Vertical => middle.top(px(GAP / 2.)).left_0().w_full().h_0(),
    };
    let gap = div().relative().flex_shrink_0();
    let gap = match axis {
        Axis::Horizontal => gap.w(px(GAP)).h_full(),
        Axis::Vertical => gap.h(px(GAP)).w_full(),
    };
    // Named for tests and scripts, which drag it.
    gap.child(middle.child(handle(id, axis)))
        // Above the handle, which keeps the mouse from everything below it.
        .child(double_click(on_reset))
        .id((id, 1_usize))
        .test_support()
}

/// Hears the second click of a double click without taking anything from the handle.
fn double_click(on_reset: ResetHandler) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && event.click_count == 2
                    && hitbox.is_hovered(window)
                {
                    on_reset(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// What the pointer asks for, within the limits of both areas: a share of the room without
/// the gap side by side, else a height.
fn asked(event: &DragMoveEvent<Divider>, axis: Axis, limits: Limits) -> f32 {
    let (bounds, pointer) = (event.bounds, event.event.position);
    let (room, wanted): (Pixels, Pixels) = match axis {
        Axis::Horizontal => (bounds.size.width, pointer.x - bounds.left()),
        Axis::Vertical => (bounds.size.height, bounds.bottom() - pointer.y),
    };
    let (min, max) = limits.sized;
    let room = f32::from(room) - GAP;
    let most = (room - limits.rest).min(max).max(min);
    let size = (f32::from(wanted) - GAP / 2.).clamp(min, most);
    match axis {
        Axis::Horizontal => size / room.max(1.),
        Axis::Vertical => size,
    }
}

impl RenderOnce for Split {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (axis, limits, id) = (self.axis, self.limits, self.id);
        // Far above 1 in sum: below it flexbox hands out only that part of the room.
        let grown = |share: f32, min: f32| {
            area(axis, min)
                .flex_basis(px(0.))
                .flex_grow(share * 1000.)
                .flex_shrink_1()
        };
        let (first, second) = match axis {
            Axis::Horizontal => (
                grown(self.size, limits.sized.0),
                grown(1. - self.size, limits.rest),
            ),
            Axis::Vertical => (
                area(axis, limits.rest).flex_1(),
                area(axis, limits.sized.0)
                    .flex_basis(px(self.size))
                    .flex_grow_0()
                    .flex_shrink_1(),
            ),
        };
        let on_resize = self.on_resize;
        div()
            .id(id)
            .size_full()
            .flex()
            .when(axis == Axis::Vertical, gpui_kit::Styled::flex_col)
            .on_drag_move::<Divider>(move |event, window, cx| {
                if event.drag(cx).0 == id {
                    on_resize(asked(event, axis, limits), window, cx);
                }
            })
            .child(first.child(self.first))
            .child(divider(id, axis, self.on_reset))
            .child(second.child(self.second))
    }
}

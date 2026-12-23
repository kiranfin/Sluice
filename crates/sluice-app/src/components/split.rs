//! Two areas with a divider between them that can be dragged.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AppContext as _, Axis, Div, DragMoveEvent, Empty, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, RenderOnce, Styled as _, Window,
    base::TestSupportExt as _,
    component::resizable::{ResizeHandle, resize_handle},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme;

/// Room between the two areas, which the divider is in the middle of.
const GAP: f32 = 8.;

type ResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// The divider being dragged, told apart by the id of its split.
struct Divider(&'static str);

/// How small the areas of a split may get.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The area that keeps its size.
    pub sized: (f32, f32),
    /// The area that takes the rest.
    pub rest: f32,
}

/// Two areas side by side or one above the other. One of them keeps a size of its own and
/// the other takes the rest.
#[derive(IntoElement)]
pub struct Split {
    id: &'static str,
    axis: Axis,
    size: Option<f32>,
    limits: Limits,
    first: AnyElement,
    second: AnyElement,
    on_resize: ResizeHandler,
}

impl Split {
    /// `first` left of `second`. Without a `width` the two share the room equally.
    pub fn columns(
        id: &'static str,
        width: Option<f32>,
        limits: Limits,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id,
            axis: Axis::Horizontal,
            size: width,
            limits,
            first: first.into_any_element(),
            second: second.into_any_element(),
            on_resize: Rc::new(|_, _, _| {}),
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
            ..Self::columns(id, Some(height), limits, top, bottom)
        }
    }

    /// Called with the new size of the sized area while the divider is dragged.
    #[must_use]
    pub fn on_resize(mut self, on_resize: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Rc::new(on_resize);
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
fn divider(id: &'static str, axis: Axis) -> impl IntoElement {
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
        .id((id, 1_usize))
        .test_support()
}

/// The size the pointer asks for, within the limits of both areas.
fn asked(event: &DragMoveEvent<Divider>, axis: Axis, limits: Limits) -> f32 {
    let (bounds, pointer) = (event.bounds, event.event.position);
    let (room, wanted): (Pixels, Pixels) = match axis {
        Axis::Horizontal => (bounds.size.width, pointer.x - bounds.left()),
        Axis::Vertical => (bounds.size.height, bounds.bottom() - pointer.y),
    };
    let (min, max) = limits.sized;
    let most = (f32::from(room) - limits.rest - GAP).min(max).max(min);
    (f32::from(wanted) - GAP / 2.).clamp(min, most)
}

impl RenderOnce for Split {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (axis, limits, id) = (self.axis, self.limits, self.id);
        let sized = |size: f32| {
            area(axis, limits.sized.0)
                .flex_basis(px(size))
                .flex_grow_0()
                .flex_shrink_1()
        };
        let (first, second) = match (axis, self.size) {
            (Axis::Horizontal, Some(width)) => (sized(width), area(axis, limits.rest).flex_1()),
            (Axis::Horizontal, None) => (
                area(axis, limits.sized.0).flex_1(),
                area(axis, limits.rest).flex_1(),
            ),
            (Axis::Vertical, height) => (
                area(axis, limits.rest).flex_1(),
                sized(height.unwrap_or(limits.sized.0)),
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
            .child(divider(id, axis))
            .child(second.child(self.second))
    }
}

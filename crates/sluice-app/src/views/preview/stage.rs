//! The picture itself: sized, centered, on a checkerboard, and moved by dragging it.

use gpui_kit::{
    AnyElement, Bounds, Context, ImageSource, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Role, ScrollEvent,
    Size, StatefulInteractiveElement as _, Styled as _, Window, base::TestSupportExt as _, canvas,
    div, fill, img, point, px, size,
};
use sluice_core::{PictureKind, fit_scale};

use super::{PreviewView, Ready};
use crate::theme;

/// Room left free around a fitted picture.
const MARGIN: f32 = 16.;
/// One field of the checkerboard.
const FIELD: f32 = 9.;

/// How large the picture is shown, as a share of its own size.
#[allow(clippy::cast_precision_loss, reason = "sides of pictures are small")]
pub(super) fn scale(ready: &Ready, room: Size<Pixels>) -> f32 {
    if let Some(percent) = ready.zoom {
        return f32::from(percent) / 100.;
    }
    let picture = (ready.picture.width as f32, ready.picture.height as f32);
    let room = (
        f32::from(room.width) - 2. * MARGIN,
        f32::from(room.height) - 2. * MARGIN,
    );
    fit_scale(picture, room)
}

/// The room of the picture, which tells the view how large it is.
pub(super) fn stage(ready: &Ready, room: Size<Pixels>, cx: &Context<PreviewView>) -> AnyElement {
    let view = cx.entity();
    let measure = canvas(
        move |bounds, window, cx| {
            if view.read(cx).room != bounds.size {
                let view = view.clone();
                window.defer(cx, move |_, cx| {
                    view.update(cx, |this, cx| {
                        this.room = bounds.size;
                        cx.notify();
                    });
                });
            }
        },
        |_, (), _, _| {},
    );
    let measured = room.width > px(0.);
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(measure.absolute().size_full())
        .children(measured.then(|| scrolled(ready, room, cx)))
        .into_any_element()
}

/// The picture in an area that scrolls once it is larger than the room.
#[allow(clippy::cast_precision_loss, reason = "sides of pictures are small")]
fn scrolled(ready: &Ready, room: Size<Pixels>, cx: &Context<PreviewView>) -> AnyElement {
    let scale = scale(ready, room);
    let shown = size(
        px((ready.picture.width as f32 * scale).max(1.)),
        px((ready.picture.height as f32 * scale).max(1.)),
    );
    let around = px(2. * MARGIN);
    let area = div()
        .id("preview-area")
        .flex_none()
        .w(room.width.max(shown.width + around))
        .h(room.height.max(shown.height + around))
        .flex()
        .items_center()
        .justify_center()
        .on_scroll(cx.listener(wheel))
        .on_mouse_down(MouseButton::Left, cx.listener(grab))
        .on_mouse_move(cx.listener(pull))
        .on_mouse_up(MouseButton::Left, cx.listener(release))
        .child(picture(ready, shown));
    div()
        .id("preview-stage")
        .test_support()
        .size_full()
        .overflow_scroll()
        .track_scroll(&ready.scroll)
        .child(area)
        .into_any_element()
}

fn picture(ready: &Ready, shown: Size<Pixels>) -> AnyElement {
    let kind = ready.picture.kind;
    let image = img(ImageSource::Render(ready.picture.image.clone()))
        // Without an id an animation does not move.
        .id("preview-image")
        .size_full();
    let label = format!(
        "{} × {}",
        f32::from(shown.width).round(),
        f32::from(shown.height).round()
    );
    div()
        .id("preview-picture")
        .test_support()
        .role(Role::Image)
        .aria_label(label)
        .relative()
        .flex_none()
        .w(shown.width)
        .h(shown.height)
        // Where nothing can be seen through, there is nothing to lay under it.
        .children((kind != PictureKind::Jpeg).then(checkerboard))
        .child(image)
        .into_any_element()
}

/// Two colors of the theme in small fields, so that transparency shows.
fn checkerboard() -> impl IntoElement {
    let fields = canvas(
        |_, _, _| {},
        |bounds, (), window, cx| {
            let colors = &theme::current(cx).colors;
            let (base, field) = (colors.panel, colors.control_hover);
            // Only what is on screen: a picture can be many times larger than that.
            let seen = bounds.intersect(&window.content_mask().bounds);
            window.paint_quad(fill(seen, base));
            for square in squares(bounds, seen) {
                window.paint_quad(fill(square, field));
            }
        },
    );
    fields.absolute().size_full()
}

/// Every other field of a board over `board`, as far as it lies in `seen`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a count of fields on one screen"
)]
fn squares(board: Bounds<Pixels>, seen: Bounds<Pixels>) -> impl Iterator<Item = Bounds<Pixels>> {
    let field = px(FIELD);
    let count = |length: Pixels| (length / field).floor().max(0.) as usize;
    let end = |length: Pixels| (length / field).ceil().max(0.) as usize;
    let columns = count(seen.left() - board.left())..end(seen.right() - board.left());
    let rows = count(seen.top() - board.top())..end(seen.bottom() - board.top());
    rows.flat_map(move |row| {
        let odd = columns
            .clone()
            .filter(move |column| (row + column) % 2 == 1);
        odd.map(move |column| {
            let corner = point(
                board.left() + field * column as f32,
                board.top() + field * row as f32,
            );
            Bounds::new(corner, size(field, field)).intersect(&seen)
        })
    })
}

/// Ctrl and the wheel zoom; the wheel alone scrolls.
fn wheel(
    this: &mut PreviewView,
    event: &ScrollEvent,
    window: &mut Window,
    cx: &mut Context<PreviewView>,
) {
    if !event.modifiers.control {
        return;
    }
    cx.stop_propagation();
    let turned = event.delta.pixel_delta(px(20.)).y;
    if turned != px(0.) {
        this.zoom_step(turned > px(0.), window, cx);
    }
}

fn grab(
    this: &mut PreviewView,
    event: &MouseDownEvent,
    _: &mut Window,
    _: &mut Context<PreviewView>,
) {
    if let Some(ready) = this.ready() {
        ready.drag = Some((event.position, ready.scroll.offset()));
    }
}

fn pull(
    this: &mut PreviewView,
    event: &MouseMoveEvent,
    _: &mut Window,
    cx: &mut Context<PreviewView>,
) {
    let Some(ready) = this.ready() else {
        return;
    };
    let held = event.pressed_button == Some(MouseButton::Left);
    let Some((from, offset)) = ready.drag.filter(|_| held) else {
        ready.drag = None;
        return;
    };
    ready.scroll.set_offset(offset + (event.position - from));
    cx.notify();
}

fn release(this: &mut PreviewView, _: &MouseUpEvent, _: &mut Window, _: &mut Context<PreviewView>) {
    if let Some(ready) = this.ready() {
        ready.drag = None;
    }
}

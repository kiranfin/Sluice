//! A list that moves on while the pointer is at its upper or lower edge or past it, as
//! when a frame is pulled or files are dragged over it.

use std::time::Duration;

use gpui_kit::{Pixels, UniformListScrollHandle, point, px};

/// How often the list moves on.
pub(crate) const TICK: Duration = Duration::from_millis(16);

/// Moves the list on if `y` is closer than `band` to its upper or lower edge or past it,
/// faster the further it is. `row` is the height of a row, which limits the pace. Returns
/// whether the list moved.
pub(crate) fn scroll_on(
    scroll: &UniformListScrollHandle,
    (row, band): (Pixels, Pixels),
    y: Pixels,
) -> bool {
    let held = scroll.0.borrow();
    let bounds = held.base_handle.bounds();
    let below = (y - (bounds.bottom() - band)).max(px(0.));
    let above = (y - (bounds.top() + band)).min(px(0.));
    let out = f32::from(below + above);
    if out == 0. {
        return false;
    }
    let step = px((out.abs() / 4. + 2.).min(f32::from(row) * 3.).copysign(out));
    let offset = held.base_handle.offset();
    let lowest = -held.base_handle.max_offset().y;
    let next = (offset.y - step).clamp(lowest, px(0.));
    held.base_handle.set_offset(point(offset.x, next));
    next != offset.y
}

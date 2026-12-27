//! One pull: where it began, which rows it reaches, and the list moving on at its edge.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui_kit::{
    App, Bounds, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point,
    Subscription, Task, UniformListScrollHandle, Window, point, px,
};

use super::{OnSweep, Swept};

/// How far the pointer moves before a press becomes a pull.
const THRESHOLD: f64 = 4.;
/// How often the list moves on while the pointer is past its edge.
const TICK: Duration = Duration::from_millis(16);

pub(super) type Shared = Rc<RefCell<State>>;

/// The list a pull runs over.
#[derive(Clone)]
pub(super) struct Pull {
    pub(super) scroll: UniformListScrollHandle,
    /// The height of one row.
    pub(super) row: Pixels,
    pub(super) count: usize,
    pub(super) told: OnSweep,
}

impl Pull {
    fn bounds(&self) -> Bounds<Pixels> {
        self.scroll.0.borrow().base_handle.bounds()
    }

    /// How far down in the whole list `y` of the window is, kept to what is in sight.
    fn in_list(&self, y: Pixels) -> Pixels {
        let bounds = self.bounds();
        let lowest = (bounds.bottom() - px(1.)).max(bounds.top());
        let scrolled = self.scroll.0.borrow().base_handle.offset().y;
        y.clamp(bounds.top(), lowest) - bounds.top() - scrolled
    }

    fn row_at(&self, down: Pixels) -> usize {
        let rows = f32::from(down.max(px(0.))) / f32::from(self.row);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let row = rows.floor() as usize;
        row
    }

    /// Moves the list on if `y` is above or below it, faster the further out it is.
    fn scroll_on(&self, y: Pixels) {
        let bounds = self.bounds();
        let out = f32::from((y - bounds.bottom()).max(px(0.)) + (y - bounds.top()).min(px(0.)));
        if out == 0. {
            return;
        }
        let step = px((out.abs() / 4. + 2.)
            .min(f32::from(self.row) * 3.)
            .copysign(out));
        let held = self.scroll.0.borrow();
        let offset = held.base_handle.offset();
        let lowest = -held.base_handle.max_offset().y;
        let next = (offset.y - step).clamp(lowest, px(0.));
        held.base_handle.set_offset(point(offset.x, next));
    }
}

struct Press {
    /// Where the button went down, in the window.
    at: Point<Pixels>,
    /// The same, down in the whole list.
    down: Pixels,
    held: Modifiers,
    pulling: bool,
    /// Escape ended it; the button is still down.
    cancelled: bool,
    pointer: Point<Pixels>,
    /// The rows last reported.
    rows: (usize, usize),
}

#[derive(Default)]
pub(super) struct State {
    press: Option<Press>,
    /// Both live only while the pointer pulls.
    scrolling: Option<Task<()>>,
    keys: Option<Subscription>,
}

impl State {
    pub(super) fn press(&mut self, event: &MouseDownEvent, pull: &Pull) {
        self.stop();
        let down = pull.in_list(event.position.y);
        let row = pull.row_at(down);
        self.press = Some(Press {
            at: event.position,
            down,
            held: event.modifiers,
            pulling: false,
            cancelled: false,
            pointer: event.position,
            rows: (row, row),
        });
    }

    fn stop(&mut self) {
        self.press = None;
        self.scrolling = None;
        self.keys = None;
    }

    /// Ends the pull. The press is kept until the button is up, so that letting go does
    /// not count as a click.
    fn cancel(&mut self) {
        self.scrolling = None;
        if let Some(press) = self.press.as_mut() {
            press.pulling = false;
            press.cancelled = true;
        }
    }

    fn pulling(&self) -> bool {
        self.press.as_ref().is_some_and(|press| press.pulling)
    }

    /// The rows under the pull now, if they are others than last time.
    fn reach(&mut self, pull: &Pull) -> Option<Swept> {
        let press = self.press.as_mut().filter(|press| press.pulling)?;
        let rows = (press.rows.0, pull.row_at(pull.in_list(press.pointer.y)));
        let new = rows != press.rows;
        press.rows = rows;
        new.then_some(Swept::Reached {
            from: rows.0,
            to: rows.1,
        })
    }

    /// The frame on the screen, cut to `area`.
    pub(super) fn frame(&self, pull: &Pull, area: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
        let press = self.press.as_ref().filter(|press| press.pulling)?;
        let list = pull.bounds();
        let top = list.top() + pull.scroll.0.borrow().base_handle.offset().y;
        let keep = |at: Point<Pixels>| {
            point(
                at.x.clamp(area.left(), area.right()),
                at.y.clamp(list.top(), list.bottom()),
            )
        };
        let start = keep(point(press.at.x, top + press.down));
        let end = keep(press.pointer);
        Some(Bounds::from_corners(start.min(&end), start.max(&end)))
    }
}

/// Tells the owner, with nothing borrowed, and draws what follows.
fn tell(pull: &Pull, swept: Swept, window: &mut Window, cx: &mut App) {
    (pull.told)(swept, window, cx);
    window.refresh();
}

pub(super) fn moved(
    state: &Shared,
    pull: &Pull,
    event: &MouseMoveEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if state.borrow().press.is_none() {
        return;
    }
    // Let go where the window did not hear of it.
    if event.pressed_button != Some(MouseButton::Left) {
        released(state, pull, window, cx);
        return;
    }
    let began = {
        let mut held = state.borrow_mut();
        let Some(press) = held.press.as_mut().filter(|press| !press.cancelled) else {
            return;
        };
        press.pointer = event.position;
        let far = (event.position - press.at).magnitude() > THRESHOLD;
        let began = !press.pulling && far;
        press.pulling |= far;
        began.then_some(press.held)
    };
    // Files are dragged instead: the press was on something that can be carried.
    if cx.has_active_drag() {
        state.borrow_mut().stop();
        return;
    }
    if let Some(held) = began {
        start(state, pull, window, cx);
        tell(pull, Swept::Began(held), window, cx);
        // The first row counts even while the pointer is still on it.
        let rows = state.borrow().press.as_ref().map(|press| press.rows);
        if let Some((from, to)) = rows {
            tell(pull, Swept::Reached { from, to }, window, cx);
        }
    }
    let reached = state.borrow_mut().reach(pull);
    if let Some(swept) = reached {
        tell(pull, swept, window, cx);
    } else if state.borrow().pulling() {
        window.refresh();
    }
}

/// Listens for Escape and moves the list on at its edge, until the pull ends.
fn start(state: &Shared, pull: &Pull, window: &mut Window, cx: &mut App) {
    let (held, told) = (Rc::clone(state), pull.clone());
    let keys = cx.intercept_keystrokes(move |event, window, cx| {
        if event.keystroke.key == "escape" && held.borrow().pulling() {
            cx.stop_propagation();
            held.borrow_mut().cancel();
            tell(&told, Swept::Cancelled, window, cx);
        }
    });
    let (held, told) = (Rc::downgrade(state), pull.clone());
    let scrolling = window.spawn(cx, async move |cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            let going = cx.update(|window, cx| {
                let Some(state) = held.upgrade() else {
                    return false;
                };
                let pointer = state.borrow().press.as_ref().map(|press| press.pointer);
                let Some(pointer) = pointer else {
                    return false;
                };
                told.scroll_on(pointer.y);
                // Also after a turn of the wheel, which moves the rows under the pointer.
                let reached = state.borrow_mut().reach(&told);
                if let Some(swept) = reached {
                    tell(&told, swept, window, cx);
                }
                true
            });
            if !matches!(going, Ok(true)) {
                break;
            }
        }
    });
    let mut state = state.borrow_mut();
    state.keys = Some(keys);
    state.scrolling = Some(scrolling);
}

pub(super) fn released(state: &Shared, pull: &Pull, window: &mut Window, cx: &mut App) {
    let press = {
        let mut held = state.borrow_mut();
        let press = held.press.take();
        held.stop();
        press
    };
    let Some(press) = press else {
        return;
    };
    // The row under the pointer is not to be clicked by the end of a pull.
    if press.pulling || press.cancelled {
        cx.stop_propagation();
    }
    if press.pulling {
        tell(pull, Swept::Ended, window, cx);
    } else if !press.cancelled && press.rows.0 >= pull.count {
        tell(pull, Swept::Below(press.held), window, cx);
    }
}

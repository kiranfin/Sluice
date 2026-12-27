//! One notch of the wheel moves a list over a few frames instead of at once. It sits once
//! at the root of a window: it takes the whole notches before anything under the pointer
//! sees them and hands them on in small steps, so that every list, form and editor keeps
//! doing its own scrolling.

mod glide;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, Global, Hitbox, HitboxBehavior,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, PlatformInput, RenderOnce,
    ScrollDelta, ScrollEvent, ScrollSource, Styled as _, TouchPhase, Window, WindowId, canvas, div,
    point,
};

use glide::{Glide, PARTS, Way};

/// The places of each window that take the wheel as it comes.
#[derive(Default)]
struct Raw(HashMap<WindowId, Vec<Hitbox>>);

impl Global for Raw {}

/// Keeps the wheel over `bounds` as it comes, for what moves by whole lines such as the
/// terminal. Call it while preparing to paint.
pub(crate) fn keep_wheel_raw(bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
    let id = window.window_handle().window_id();
    cx.default_global::<Raw>()
        .0
        .entry(id)
        .or_default()
        .push(hitbox);
}

#[derive(Default)]
struct State {
    glide: Option<Glide>,
    /// Whether the next frame already takes a step.
    running: bool,
    /// Whether the event on its way is one of our own steps.
    sending: bool,
}

type Shared = Rc<RefCell<State>>;

/// The parts of a line of a whole notch. A touchpad gives fractions of a line, which pass.
#[allow(clippy::cast_possible_truncation)]
fn notch(delta: ScrollDelta) -> Option<Way> {
    let ScrollDelta::Lines(lines) = delta else {
        return None;
    };
    let whole = lines.x.fract() == 0. && lines.y.fract() == 0.;
    let way = (lines.x as i32, lines.y as i32);
    (whole && way != (0, 0)).then(|| (way.0.saturating_mul(PARTS), way.1.saturating_mul(PARTS)))
}

fn over_raw(window: &Window, cx: &App) -> bool {
    let id = window.window_handle().window_id();
    cx.try_global::<Raw>()
        .and_then(|raw| raw.0.get(&id))
        .is_some_and(|places| places.iter().any(|place| place.is_hovered(window)))
}

fn wheel(state: &Shared, event: &ScrollEvent, window: &mut Window, cx: &mut App) {
    if state.borrow().sending || cx.reduce_motion() || event.modifiers.control {
        return;
    }
    let Some(way) = notch(event.delta) else {
        return;
    };
    if over_raw(window, cx) {
        return;
    }
    cx.stop_propagation();
    let now = cx.background_executor().now();
    let mut held = state.borrow_mut();
    match held.glide.as_mut() {
        Some(glide) => glide.add(way, now),
        None => held.glide = Some(Glide::new(way, now)),
    }
    if !std::mem::replace(&mut held.running, true) {
        next_step(Rc::clone(state), window);
    }
}

fn next_step(state: Shared, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        let now = cx.background_executor().now();
        let step = state.borrow_mut().glide.as_mut().map(|glide| {
            let step = glide.advance(now);
            (step, glide.arrived())
        });
        let Some((step, arrived)) = step else {
            state.borrow_mut().running = false;
            return;
        };
        if step != (0, 0) {
            send(&state, step, window, cx);
        }
        if arrived {
            let mut held = state.borrow_mut();
            held.glide = None;
            held.running = false;
        } else {
            next_step(state, window);
        }
    });
}

/// Hands one step on as a turn of the wheel under the pointer.
#[allow(clippy::cast_precision_loss)]
fn send(state: &Shared, step: Way, window: &mut Window, cx: &mut App) {
    let lines = point(step.0 as f32 / PARTS as f32, step.1 as f32 / PARTS as f32);
    let event = ScrollEvent {
        position: window.mouse_position(),
        delta: ScrollDelta::Lines(lines),
        modifiers: window.modifiers(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    };
    state.borrow_mut().sending = true;
    window.dispatch_event(PlatformInput::Scroll(event), cx);
    state.borrow_mut().sending = false;
}

/// Catches the wheel; drawn first, so that it hears of a turn before everything else.
fn catcher(state: Shared) -> impl IntoElement {
    canvas(
        |_, window, cx| {
            let id = window.window_handle().window_id();
            cx.default_global::<Raw>().0.remove(&id);
        },
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    wheel(&state, event, window, cx);
                }
            });
        },
    )
    .absolute()
}

/// The content of a window, in which the wheel moves over frames.
#[derive(IntoElement)]
pub struct SmoothScroll {
    content: AnyElement,
}

impl SmoothScroll {
    /// `content` should fill the window.
    #[must_use]
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
        }
    }
}

impl RenderOnce for SmoothScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state("smooth-scroll", cx, |_, _| Shared::default());
        let state = Rc::clone(state.read(cx));
        // A click or a key moves the list by itself; the rest of a turn must not follow.
        let (on_key, on_click) = (Rc::clone(&state), Rc::clone(&state));
        div()
            .size_full()
            .capture_key_down(move |_, _, _| on_key.borrow_mut().glide = None)
            .capture_any_mouse_down(move |_, _, _| on_click.borrow_mut().glide = None)
            .child(catcher(state))
            .child(self.content)
    }
}

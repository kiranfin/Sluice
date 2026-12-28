//! A color chosen on a wheel, with a slider for its brightness and a field for its code.

use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, Context, DispatchPhase, Entity, EventEmitter,
    HitboxBehavior, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, Role,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, base::TestSupportExt as _,
    canvas, div, img, linear_color_stop, linear_gradient, point, px,
};
use sluice_core::{AccentColor, Hsv};

use super::{FieldEvent, FieldState, TextField, field_state};
use crate::{strings, theme};

/// Size of the wheel and of the ring that marks the color on it.
const WHEEL: f32 = 150.;
const MARK: f32 = 14.;
/// Size of the brightness slider and of its knob.
const TRACK: (f32, f32) = (160., 14.);
const KNOB: f32 = 18.;

/// A color was chosen.
pub struct ColorPicked(pub AccentColor);

/// The parts the pointer can drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Wheel,
    Slider,
}

/// The wheel with its slider and field. Views keep it while it is on screen.
pub struct ColorWheel {
    /// Kept beside the color, which does not say its hue when it is black or grey.
    hsv: Hsv,
    code: Entity<FieldState>,
    /// What the pointer drags.
    held: Option<Part>,
    _typed: Subscription,
}

impl EventEmitter<ColorPicked> for ColorWheel {}

impl ColorWheel {
    /// A wheel that shows `color`.
    pub fn new(color: AccentColor, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let code = field_state("#RRGGBB", false, window, cx);
        code.update(cx, |state, cx| state.set_value(color.text(), window, cx));
        let typed = cx.subscribe(&code, |this, code, event: &FieldEvent, cx| {
            if !matches!(event, FieldEvent::Change) {
                return;
            }
            let written = AccentColor::parse(&code.read(cx).value());
            if let Some(color) = written.filter(|&color| color != this.hsv.color()) {
                this.hsv = color.hsv();
                cx.emit(ColorPicked(color));
                cx.notify();
            }
        });
        Self {
            hsv: color.hsv(),
            code,
            held: None,
            _typed: typed,
        }
    }

    /// Takes what the pointer at `position` asks for.
    fn point(
        &mut self,
        part: Part,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let from_left = f32::from(position.x - bounds.left());
        self.hsv = match part {
            Part::Wheel => {
                let radius = WHEEL / 2.;
                let up = radius - f32::from(position.y - bounds.top());
                Hsv::at_wheel((from_left - radius) / radius, up / radius, self.hsv.value)
            }
            Part::Slider => Hsv {
                value: ((from_left - KNOB / 2.) / (TRACK.0 - KNOB)).clamp(0., 1.),
                ..self.hsv
            },
        };
        let color = self.hsv.color();
        self.code
            .update(cx, |state, cx| state.set_value(color.text(), window, cx));
        cx.emit(ColorPicked(color));
        cx.notify();
    }

    /// Follows the pointer from a press on `part` until the button is let go, also outside.
    fn follow(part: Part, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| {
                let pressed = view.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    let ours = event.button == MouseButton::Left && hitbox.is_hovered(window);
                    if phase == DispatchPhase::Bubble && ours {
                        pressed.update(cx, |this, cx| {
                            this.held = Some(part);
                            this.point(part, event.position, bounds, window, cx);
                        });
                    }
                });
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    let dragging = event.pressed_button == Some(MouseButton::Left);
                    if phase == DispatchPhase::Bubble && dragging {
                        moved.update(cx, |this, cx| {
                            if this.held == Some(part) {
                                this.point(part, event.position, bounds, window, cx);
                            }
                        });
                    }
                });
                let released = view.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        released.update(cx, |this, _| this.held = None);
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    fn wheel(&self, cx: &mut Context<Self>) -> AnyElement {
        let color = self.hsv.color();
        let (x, y) = self.hsv.on_wheel();
        let at = |share: f32| px(WHEEL / 2. + share * WHEEL / 2. - MARK / 2.);
        let mark = ring(color, MARK).absolute().left(at(x)).top(at(-y));
        div()
            .id("accent-wheel")
            .test_support()
            .relative()
            .size(px(WHEEL))
            .flex_shrink_0()
            .cursor_crosshair()
            .child(img("images/color-wheel.png").size(px(WHEEL)))
            .child(mark)
            .child(Self::follow(Part::Wheel, cx))
            .into_any_element()
    }

    fn slider(&self, cx: &mut Context<Self>) -> AnyElement {
        let color = self.hsv.color();
        let full = Hsv {
            value: 1.,
            ..self.hsv
        };
        let black = linear_color_stop(rgb(AccentColor::BLACK), 0.);
        let bright = linear_color_stop(rgb(full.color()), 1.);
        let track = div()
            .absolute()
            .left_0()
            .top(px((KNOB - TRACK.1) / 2.))
            .w(px(TRACK.0))
            .h(px(TRACK.1))
            .rounded(px(TRACK.1))
            .border_1()
            .border_color(theme::current(cx).colors.line)
            .bg(linear_gradient(90., black, bright));
        let knob = ring(color, KNOB)
            .absolute()
            .top_0()
            .left(px(self.hsv.value * (TRACK.0 - KNOB)));
        div()
            .id("accent-brightness")
            .test_support()
            .role(Role::Slider)
            .aria_label(strings::BRIGHTNESS)
            .aria_numeric_value(f64::from(self.hsv.value))
            .relative()
            .w(px(TRACK.0))
            .h(px(KNOB))
            .cursor_pointer()
            .child(track)
            .child(knob)
            .child(Self::follow(Part::Slider, cx))
            .into_any_element()
    }
}

fn rgb(color: AccentColor) -> gpui_kit::Rgba {
    gpui_kit::rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}

/// A dot of `color` with a ring that is seen on it, wherever it lies.
fn ring(color: AccentColor, size: f32) -> gpui_kit::Div {
    let shadow = BoxShadow {
        color: gpui_kit::black().opacity(0.5),
        offset: point(px(0.), px(0.)),
        blur_radius: px(3.),
        spread_radius: px(0.),
        inset: false,
    };
    div()
        .size(px(size))
        .rounded(px(size))
        .border_2()
        .border_color(rgb(color.ink()))
        .bg(rgb(color))
        .shadow(vec![shadow])
}

impl Render for ColorWheel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let code = TextField::new("accent-code", strings::COLOR_CODE, &self.code).bare();
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(self.wheel(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(self.slider(cx))
                    .child(div().w(px(110.)).child(code)),
            )
    }
}

/// The color a wheel is opened with when none was chosen yet: the one that is on screen.
pub fn accent_on_screen(cx: &App) -> AccentColor {
    theme::current(cx).colors.main_color()
}

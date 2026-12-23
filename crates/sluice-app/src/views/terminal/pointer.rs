//! What the mouse does in the terminal: selecting, scrolling and opening addresses.

use gpui_kit::{
    Context, DispatchPhase, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, ScrollDelta, ScrollEvent, Window,
};

use super::TerminalView;
use crate::model::{Grain, ScreenLink, Spot};

/// What the mouse is doing.
#[derive(Default)]
pub(super) struct Pointer {
    /// The button is down and the pointer stretches a selection.
    selecting: bool,
    /// The address under the pointer.
    pub(super) link: Option<ScreenLink>,
    /// Whether Ctrl is held, which a click needs to open an address.
    pub(super) control: bool,
    /// Turns of the wheel that have not made a whole line yet.
    wheel: f32,
}

impl TerminalView {
    fn spot(&self, position: Point<Pixels>) -> Option<Spot> {
        let (row, column, right_half) = self.grid?.cell_at(position);
        Some(Spot {
            row,
            column,
            right_half,
        })
    }

    fn link_under(&self, position: Point<Pixels>, cx: &Context<Self>) -> Option<ScreenLink> {
        let spot = self.spot(position)?;
        self.terminal.read(cx).screen()?.link(spot)
    }

    pub(super) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.take_keyboard(window, cx);
        if event.modifiers.control
            && let Some(link) = self.link_under(event.position, cx)
        {
            return cx.open_url(&link.url);
        }
        let Some(spot) = self.spot(event.position) else {
            return;
        };
        let grain = match event.click_count {
            0 | 1 => Grain::Character,
            2 => Grain::Word,
            _ => Grain::Line,
        };
        self.pointer.selecting = true;
        self.change(|screen| screen.select(spot, grain), cx);
    }

    /// Follows the pointer also outside the grid, where a selection is dragged to scroll.
    pub(super) fn watch_pointer(view: &Entity<Self>, window: &mut Window) {
        let moved = view.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                moved.update(cx, |this, cx| this.mouse_move(event, window, cx));
            }
        });
        let released = view.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                released.update(cx, |this, _| this.pointer.selecting = false);
            }
        });
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(grid) = self.grid else {
            return;
        };
        if self.pointer.selecting && event.pressed_button == Some(MouseButton::Left) {
            let (beyond, spot) = (grid.beyond(event.position), self.spot(event.position));
            self.change(
                |screen| {
                    screen.scroll(beyond);
                    if let Some(spot) = spot {
                        screen.select_to(spot);
                    }
                },
                cx,
            );
            return;
        }
        self.pointer.selecting = false;
        let inside = grid.beyond(event.position) == 0
            && window.viewport_size().width > event.position.x
            && event.position.x >= grid.origin.x;
        let link = inside
            .then(|| self.link_under(event.position, cx))
            .flatten();
        if link != self.pointer.link || event.modifiers.control != self.pointer.control {
            self.pointer.link = link;
            self.pointer.control = event.modifiers.control;
            cx.notify();
        }
    }

    pub(super) fn wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(grid) = self.grid else {
            return;
        };
        self.pointer.wheel += match event.delta {
            ScrollDelta::Lines(lines) => lines.y,
            ScrollDelta::Pixels(pixels) => pixels.y / grid.cell.height,
        };
        let whole = self.pointer.wheel.trunc();
        if whole == 0. {
            return;
        }
        self.pointer.wheel -= whole;
        // A turn of the wheel is a handful of lines.
        #[allow(clippy::cast_possible_truncation)]
        let lines = whole as i32;
        self.terminal
            .update(cx, |terminal, cx| terminal.wheel(lines, cx));
    }
}

//! What happens while files are dragged: the folder the pointer rests on opens, the lists
//! move on at their edges, and Escape gives all of it up.

use std::{rc::Rc, time::Duration};

use gpui_kit::{Context, DragMoveEvent, Pixels, Point, Subscription, Task, WeakEntity, Window, px};
use sluice_core::Entry;

use super::{
    Files,
    side::{Dragged, Side},
};
use crate::{
    components::{
        edge_scroll::{self, TICK},
        hush,
    },
    model::{ColumnOrigin, Place},
    theme,
};

/// How long the pointer rests on a folder before it opens.
const DWELL: Duration = Duration::from_millis(700);

/// The drag over this view, if there is one.
#[derive(Default)]
pub(super) struct Drag {
    /// What is dragged, to tell one drag from the next.
    entries: Option<Rc<Vec<Entry>>>,
    pointer: Point<Pixels>,
    /// The folder under the pointer, and the one before the last move.
    over: Option<(Side, Place)>,
    before: Option<(Side, Place)>,
    /// Opens the folder once the pointer has rested on it.
    dwell: Option<Task<()>>,
    /// Where this PC and the server were before the drag opened folders there.
    origins: [Option<ColumnOrigin>; 2],
    /// Moves the lists on and listens for Escape.
    _running: Option<(Task<()>, Subscription)>,
}

impl Files {
    /// Every move of a drag comes here first, before what lies under the pointer hears of it.
    pub(super) fn drag_moved(
        &mut self,
        event: &DragMoveEvent<Dragged>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        hush(cx);
        let entries = Rc::clone(&event.drag(cx).entries);
        let known = self.drag.entries.as_ref();
        if !known.is_some_and(|known| Rc::ptr_eq(known, &entries)) {
            self.drag = Drag {
                entries: Some(entries),
                _running: Some(Self::watch_drag(window, cx)),
                ..Drag::default()
            };
        }
        self.drag.pointer = event.event.position;
        self.drag.before = self.drag.over.take();
    }

    /// The pointer is over a folder that would take the drag.
    pub(super) fn drag_over(&mut self, side: Side, folder: Place, cx: &mut Context<Self>) {
        let over = (side, folder);
        let resting = self.drag.before.as_ref() == Some(&over);
        self.drag.over = Some(over.clone());
        if !resting {
            self.drag.dwell = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(DWELL).await;
                // The view is gone when the window closes; then nothing is dragged.
                this.update(cx, |this, cx| this.spring(&over, cx)).ok();
            }));
        }
    }

    /// Opens the folder the pointer has rested on.
    fn spring(&mut self, over: &(Side, Place), cx: &mut Context<Self>) {
        let (side, folder) = over;
        let column = self.column(*side, cx);
        if !cx.has_active_drag()
            || self.drag.over.as_ref() != Some(over)
            || column.read(cx).place() == Some(folder)
        {
            return;
        }
        let kept = &mut self.drag.origins[usize::from(*side == Side::Remote)];
        if kept.is_none() {
            *kept = column.read(cx).origin();
        }
        if let Some(origin) = kept {
            column.update(cx, |column, cx| column.spring(folder.clone(), origin, cx));
        }
    }

    fn watch_drag(window: &mut Window, cx: &mut Context<Self>) -> (Task<()>, Subscription) {
        let view: WeakEntity<Self> = cx.weak_entity();
        let escape = cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key == "escape" && cx.has_active_drag() {
                cx.stop_propagation();
                // The view is gone when the window closes, and the drag with it.
                view.update(cx, |this, cx| this.give_up_drag(window, cx))
                    .ok();
            }
        });
        let ticks = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = this.update_in(cx, Self::tick_drag);
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        });
        (ticks, escape)
    }

    /// Moves a list on if the pointer is at its edge; `false` once nothing is dragged.
    fn tick_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !cx.has_active_drag() {
            self.drag = Drag::default();
            return false;
        }
        let row = px(f32::from(
            theme::current(cx).appearance.density.row_height(),
        ));
        for &side in self.visible_sides(cx) {
            let scroll = self.column(side, cx).read(cx).scroll.clone();
            let list = scroll.0.borrow().base_handle.bounds();
            if list.contains(&self.drag.pointer)
                && edge_scroll::scroll_on(&scroll, (row, row), self.drag.pointer.y)
            {
                // Another row is under the pointer now.
                self.drag.over = None;
                window.refresh();
            }
        }
        true
    }

    /// Ends the drag and shows the folders it began in.
    fn give_up_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_active_drag(window);
        let origins = std::mem::take(&mut self.drag).origins;
        for (side, origin) in [Side::Local, Side::Remote].into_iter().zip(origins) {
            if let Some(origin) = origin {
                self.column(side, cx)
                    .update(cx, |column, cx| column.restore(origin, cx));
            }
        }
        window.refresh();
    }
}

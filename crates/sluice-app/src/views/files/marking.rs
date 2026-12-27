//! Marking rows with a frame: what the pull over the list does with the selection.

use gpui_kit::{AnyElement, Context, IntoElement as _, Modifiers, UniformListScrollHandle};

use super::column::ColumnView;
use crate::{
    components::{Sweep, Swept},
    model::{Column, Frame, Selection},
};

impl ColumnView {
    /// `list` with its `count` rows, on which a frame can be pulled.
    pub(super) fn marking(
        &self,
        list: AnyElement,
        rows: (&UniformListScrollHandle, usize),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = cx.entity();
        let id = self.side().id("local-marking", "remote-marking");
        Sweep::new(id, list, rows, move |swept, _, cx| {
            view.update(cx, |this, cx| this.swept(swept, cx));
        })
        .into_any_element()
    }

    fn swept(&mut self, swept: Swept, cx: &mut Context<Self>) {
        match swept {
            Swept::Began(keys) => {
                let before = self.model.read(cx).held_selection();
                self.marking = Some((before, Frame::held(keys.control, keys.shift)));
            }
            Swept::Reached { from, to } => self.mark_rows((from, to), cx),
            Swept::Ended => self.marking = None,
            Swept::Cancelled => {
                if let Some((before, _)) = self.marking.take() {
                    self.put(before, cx);
                }
            }
            Swept::Below(keys) => self.clicked_below(keys, cx),
        }
    }

    fn mark_rows(&mut self, (from, to): (usize, usize), cx: &mut Context<Self>) {
        // A folder that is being named takes the first row, which is no entry yet.
        let added = usize::from(self.adds_folder());
        let rows = (from.saturating_sub(added), to.saturating_sub(added));
        let Some((before, how)) = &self.marking else {
            return;
        };
        let shown = self.model.read(cx).shown();
        let marked = Selection::framed(before, rows, *how, &shown);
        self.put(marked, cx);
    }

    fn put(&self, selected: Selection, cx: &mut Context<Self>) {
        self.model
            .update(cx, |column, cx| column.set_selection(selected, cx));
    }

    /// A click on the free space below the rows lets go of the selection.
    fn clicked_below(&self, keys: Modifiers, cx: &mut Context<Self>) {
        if !keys.control && !keys.shift {
            self.model.update(cx, Column::deselect);
        }
    }
}

//! Typed characters. They arrive here and not as keys, so that umlauts, dead keys and
//! input methods work as everywhere in Windows.

use std::ops::Range;

use gpui_kit::{
    Bounds, ClipboardItem, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window,
};
use sluice_core::paste_asks;

use super::TerminalView;

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        // An input method only composes where there is a place to type into.
        Some(UTF16Selection {
            range: 0..0,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    /// Windows asks to paste, for example from another program.
    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            self.offer(text, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Dictation and the like can bring whole lines, which count as pasted.
        if paste_asks(text) {
            return self.offer(text.to_owned(), window, cx);
        }
        if !text.is_empty() {
            let bytes = text.as_bytes().to_vec();
            self.terminal
                .update(cx, |terminal, cx| terminal.send(bytes, cx));
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        // Nothing is sent before the input method is done with it.
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        element: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        // Where the input method shows its choices: at the cursor.
        let grid = self.grid?;
        let cursor = self.terminal.read(cx).screen()?.image().cursor;
        let corner = cursor.map_or(element.origin, |at| grid.corner(at.row, at.column));
        Some(Bounds::new(corner, grid.cell))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

//! The filter above a list: opening its field, typing into it and closing it.

use gpui_kit::{
    AnyElement, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Subscription, Window, div,
};

use super::column::ColumnView;
use crate::{
    components::{FieldEvent, FieldState, IconButton, field_state, filter_bar},
    strings,
};

/// The field of an open filter.
pub(super) struct FilterField {
    pub(super) field: Entity<FieldState>,
    _events: Subscription,
}

impl ColumnView {
    /// Opens the filter, or goes back into it, and gives it the keyboard.
    pub(super) fn open_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |column, cx| {
            if column.filter().is_none() {
                column.set_filter(Some(String::new()), cx);
            }
        });
        let filter = self.filter.get_or_insert_with(|| {
            let field = field_state(strings::FILTER_HINT, false, window, cx);
            let events = cx.subscribe(&field, |this, field, event, cx| {
                if matches!(event, FieldEvent::Change) {
                    let typed = field.read(cx).value().to_string();
                    this.model
                        .update(cx, |column, cx| column.set_filter(Some(typed), cx));
                }
            });
            FilterField {
                field,
                _events: events,
            }
        });
        let focus = filter.field.focus_handle(cx);
        // After this frame, so that the field is there and a closing menu has let go.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// Closes the filter and hands the keyboard back to the list; `false` if none was open.
    pub(super) fn close_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.filter.take().is_none() {
            return false;
        }
        self.model
            .update(cx, |column, cx| column.set_filter(None, cx));
        self.focus.focus(window, cx);
        cx.notify();
        true
    }

    /// Removes the field once the column has dropped its filter.
    pub(super) fn drop_outdated_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).filter().is_some() {
            return;
        }
        if let Some(filter) = self.filter.take()
            && filter.field.focus_handle(cx).is_focused(window)
        {
            self.focus.focus(window, cx);
        }
    }

    /// The row with the field, while the filter is open.
    pub(super) fn filter_row(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let filter = self.filter.as_ref()?;
        let column = self.model.read(cx);
        let typed = column.filter().is_some_and(|text| !text.trim().is_empty());
        let hits =
            typed.then(|| strings::filter_hits(column.shown().len(), column.listed().len()).into());
        let close = IconButton::new(
            self.side.id("local-filter-close", "remote-filter-close"),
            "close",
            strings::CLOSE_FILTER,
            cx.listener(|this, _, window, cx| {
                this.close_filter(window, cx);
            }),
        );
        let id = self.side.id("local-filter", "remote-filter");
        let bar = filter_bar(id, &filter.field, hits, close, window, cx);
        let view = cx.entity();
        let row = div()
            .flex_shrink_0()
            .capture_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    view.update(cx, |this, cx| {
                        this.close_filter(window, cx);
                    });
                }
            })
            .child(bar);
        Some(row.into_any_element())
    }
}

//! Narrowing the list to the names that hold what is typed.

use std::rc::Rc;

use gpui_kit::Context;
use sluice_core::{Entry, keeps};

use super::Column;

impl Column {
    /// What is typed into the filter; `None` while its field is closed.
    #[must_use]
    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
    }

    /// Everything the list would show without the filter. What acts on the whole folder
    /// takes this, so that a filter leaves nothing out.
    #[must_use]
    pub fn listed(&self) -> Rc<Vec<Entry>> {
        Rc::clone(&self.listed)
    }

    /// Opens, changes or closes the filter.
    pub fn set_filter(&mut self, filter: Option<String>, cx: &mut Context<Self>) {
        if self.filter != filter {
            self.filter = filter;
            self.narrow(cx);
        }
    }

    /// Closes a filter that would hide `name`.
    pub(super) fn keep_in_sight(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.filter().is_some_and(|filter| !keeps(filter, name)) {
            self.set_filter(None, cx);
        }
    }

    /// Takes from what is listed what the filter keeps.
    pub(super) fn narrow(&mut self, cx: &mut Context<Self>) {
        self.shown = match self.filter().filter(|filter| !filter.trim().is_empty()) {
            None => Rc::clone(&self.listed),
            Some(filter) => Rc::new(
                self.listed
                    .iter()
                    .filter(|entry| keeps(filter, &entry.name))
                    .cloned()
                    .collect(),
            ),
        };
        // What cannot be seen cannot be deleted or copied either.
        self.selected.retain(&self.shown);
        cx.notify();
    }
}

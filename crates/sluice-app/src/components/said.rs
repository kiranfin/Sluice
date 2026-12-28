//! Text that a screen reader reads as well. A string in a view is only drawn: it has to
//! have a role to be told of.

use std::panic::Location;

use gpui_kit::{
    Div, ElementId, InteractiveElement as _, ParentElement as _, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, div,
};

use super::file_name::shown_lines;

/// A block of `text` that is read too. Its id comes from the place that asks for it and
/// from the text; only rows made in a loop that can say the same need ids of their own
/// around it.
#[track_caller]
pub fn said(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = shown_lines(text.into());
    let at = Location::caller();
    let id = format!("said-{}-{}-{text}", at.line(), at.column());
    told(div().id(ElementId::Name(id.into())), text.clone()).child(text)
}

/// Tells a screen reader `text` for `block`, which draws it in parts of its own.
pub fn told(block: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = shown_lines(text.into());
    // Windows names a plain text by its value, the others go by the label.
    block
        .role(Role::Label)
        .aria_label(text.clone())
        .aria_value(text)
}

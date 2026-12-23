//! The word that tells how a file differs.

use gpui_kit::{AnyElement, App, IntoElement as _, ParentElement as _, Styled as _, div};

use crate::{strings, theme};

/// What is special about a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Only exists on this PC.
    New,
    /// Differs from the server copy.
    Changed,
    /// Open in the editor.
    Open,
    /// The server copy was changed after this one.
    ServerNewer,
}

/// The word in its color.
pub fn status_text(status: Status, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (label, color) = match status {
        Status::New => (strings::STATUS_NEW, c.status_new),
        Status::Changed => (strings::STATUS_CHANGED, c.status_changed),
        Status::Open => (strings::STATUS_OPEN, c.kind_config),
        Status::ServerNewer => (strings::STATUS_SERVER_NEWER, c.kind_image),
    };
    div()
        .truncate()
        .text_color(color)
        .child(label)
        .into_any_element()
}

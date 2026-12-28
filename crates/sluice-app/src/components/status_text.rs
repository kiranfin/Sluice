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
    /// The server copy was changed after this one.
    ServerNewer,
    /// Only exists on the server.
    ServerOnly,
    /// An upload is working on it.
    UnderWay,
}

impl Status {
    /// The word that says it.
    #[must_use]
    pub fn word(self) -> strings::Text {
        match self {
            Self::New => strings::STATUS_NEW,
            Self::Changed => strings::STATUS_CHANGED,
            Self::ServerNewer => strings::STATUS_SERVER_NEWER,
            Self::ServerOnly => strings::STATUS_SERVER_ONLY,
            Self::UnderWay => strings::STATUS_UNDER_WAY,
        }
    }
}

/// The word in its color.
pub fn status_text(status: Status, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let color = match status {
        Status::New => c.status_new,
        Status::Changed => c.status_changed,
        Status::ServerNewer => c.kind_image,
        Status::ServerOnly => c.muted,
        Status::UnderWay => c.accent,
    };
    div()
        .truncate()
        .text_color(color)
        .child(status.word())
        .into_any_element()
}

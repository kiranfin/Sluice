//! What fills a column: the list, or why there is none.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use sluice_core::ServerId;

use super::{
    column::ColumnView,
    side::{Request, Side},
};
use crate::{
    components::{ActionButton, ButtonKind, notice},
    model::{Column, Listing, Phase, Session, Setback},
    strings,
};

impl ColumnView {
    pub(super) fn body(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let listing = self.model.read(cx).listing().clone();
        // The row of a new folder needs a list, even in an empty folder.
        if self.adds_folder() && matches!(listing, Listing::Ready | Listing::Missing) {
            return self.list(window, cx);
        }
        match listing {
            Listing::Idle if self.offers_connections(cx) => self.welcome(cx),
            Listing::Idle => notice(strings::NOT_CONNECTED, false, None, cx),
            Listing::Loading => {
                let phase = self.session.read(cx).phase();
                let connecting = self.side == Side::Remote && matches!(phase, Phase::Connecting);
                let text = if connecting {
                    strings::CONNECTING
                } else {
                    strings::LOADING
                };
                let offered = connecting || self.model.read(cx).is_slow();
                let cancel = offered.then(|| self.cancel_wait(connecting, cx));
                notice(text, false, cancel, cx)
            }
            Listing::Failed(message) | Listing::Lost(message) => {
                let ways = match self.session.read(cx).phase() {
                    Phase::Setback(setback) if self.side == Side::Remote => {
                        self.after_setback(*setback, cx)
                    }
                    Phase::Trouble { edit, again, .. } if self.side == Side::Remote => {
                        Self::after_trouble(edit.clone(), *again, cx)
                    }
                    _ => self.retry(cx),
                };
                notice(message, true, Some(ways), cx)
            }
            Listing::Missing => notice(strings::NOT_HERE_YET, false, None, cx),
            Listing::Ready if self.model.read(cx).shown().is_empty() => {
                if self.model.read(cx).listed().is_empty() {
                    notice(strings::EMPTY_FOLDER, false, None, cx)
                } else {
                    let clear = self.clear_filter(cx);
                    notice(strings::NOTHING_MATCHES, false, Some(clear), cx)
                }
            }
            Listing::Ready => self.list(window, cx),
        }
    }

    /// Stops waiting for the server or the folder.
    fn cancel_wait(&self, connecting: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = self.side.id("local-wait-cancel", "remote-wait-cancel");
        ActionButton::new(id, strings::CANCEL, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(move |this, _, _, cx| {
                if connecting {
                    this.session.update(cx, Session::disconnect);
                } else {
                    this.model.update(cx, Column::give_up);
                }
            }))
            .into_any_element()
    }

    fn clear_filter(&self, cx: &mut Context<Self>) -> AnyElement {
        let id = self.side.id("local-filter-clear", "remote-filter-clear");
        ActionButton::new(id, strings::CLEAR_FILTER, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_filter(window, cx);
            }))
            .into_any_element()
    }

    /// Another try, or the settings of the server `edit` first.
    fn after_trouble(edit: Option<ServerId>, again: bool, cx: &mut Context<Self>) -> AnyElement {
        let again = again.then(|| {
            ActionButton::new("login-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, _, cx| this.reconnect(cx)))
        });
        let change = edit.map(|id| {
            ActionButton::new("edit-server", strings::EDIT_SERVER, ButtonKind::Secondary)
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(Request::Manage(id.clone()))))
        });
        ways([again, change])
    }

    /// Another try at a login the user was asked about, or another password first.
    fn after_setback(&self, setback: Setback, cx: &mut Context<Self>) -> AnyElement {
        let session = self.session.clone();
        let again = ActionButton::new("login-again", strings::TRY_AGAIN, ButtonKind::Secondary)
            .on_click(move |_, _, cx| session.update(cx, Session::retry));
        let refused = setback == Setback::Rejected && self.session.read(cx).takes_password();
        let session = self.session.clone();
        let other = refused.then(|| {
            ActionButton::new(
                "other-password",
                strings::OTHER_PASSWORD,
                ButtonKind::Secondary,
            )
            .on_click(move |_, _, cx| session.update(cx, Session::other_password))
        });
        ways([Some(again), other])
    }

    /// Reads the folder again, or connects again when the connection is gone.
    fn retry(&self, cx: &mut Context<Self>) -> AnyElement {
        let lost = self.side == Side::Remote && self.lost_connection(cx);
        let label = if lost {
            strings::RECONNECT
        } else {
            strings::RETRY
        };
        ActionButton::new((self.side.list_id(), 0_usize), label, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| {
                if !lost {
                    return this.model.update(cx, Column::refresh);
                }
                this.reconnect(cx);
            }))
            .into_any_element()
    }

    /// Connects to the server anew, from looking at its key on.
    fn reconnect(&self, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| {
            if let Some(id) = session.server(cx).map(|server| server.id.clone()) {
                session.connect(id, cx);
            }
        });
    }

    fn lost_connection(&self, cx: &Context<Self>) -> bool {
        match self.session.read(cx).phase() {
            Phase::Failed(_) | Phase::Setback(_) => true,
            Phase::Connected(_) => matches!(self.model.read(cx).listing(), Listing::Lost(_)),
            _ => false,
        }
    }
}

/// The buttons below why there is no list, those that make sense.
fn ways(buttons: [Option<ActionButton>; 2]) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .children(buttons.into_iter().flatten())
        .into_any_element()
}

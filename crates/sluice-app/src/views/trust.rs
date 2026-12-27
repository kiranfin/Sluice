//! The two questions about a server's key: a new one, and a changed one.

use gpui_kit::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement as _,
    Render, Styled as _, Window, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{HostKey, Previous};

use super::prompt::Cancelled;
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Dialog, MessageKind, message, mono_box, way_note,
    },
    format,
    model::{Phase, Session},
    strings, theme,
};

/// Widths of the two dialogs.
const UNKNOWN_WIDTH: f32 = 500.;
const CHANGED_WIDTH: f32 = 520.;

/// Asks about the key of the server a session is connecting to.
pub(crate) struct KeyQuestion {
    session: Entity<Session>,
    focus: FocusHandle,
    /// The connection that is asked about.
    asked: Option<u64>,
    /// The dialog takes the keyboard when it is drawn next, which only happens in the tab on
    /// screen.
    wants_keyboard: bool,
}

impl EventEmitter<Cancelled> for KeyQuestion {}

/// `ssh-ed25519` as people call it.
fn algorithm(key: &HostKey) -> String {
    key.algorithm
        .trim_start_matches("ssh-")
        .split('-')
        .next()
        .unwrap_or_default()
        .to_uppercase()
}

/// The bytes of a certificate fingerprint in a line, so that two can be compared by eye.
const BYTES_PER_LINE: usize = 16;

/// A certificate fingerprint in even lines; a key fingerprint stays as it is.
fn in_lines(value: &str) -> String {
    let bytes: Vec<&str> = value.split(':').collect();
    if bytes.len() <= BYTES_PER_LINE {
        return value.to_owned();
    }
    let lines: Vec<String> = bytes
        .chunks(BYTES_PER_LINE)
        .map(|line| line.join(":"))
        .collect();
    lines.join(":\n")
}

fn fingerprint(label: String, value: &str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_color(muted).child(label))
        .child(mono_box(in_lines(value), cx))
        .into_any_element()
}

fn text(text: &'static str) -> AnyElement {
    div().child(text).into_any_element()
}

impl KeyQuestion {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |this, _, cx| this.follow(cx)).detach();
        Self {
            session,
            focus: cx.focus_handle(),
            asked: None,
            wants_keyboard: false,
        }
    }

    /// Takes the keyboard once for every new question.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let asking = matches!(
            session.phase(),
            Phase::UnknownKey(_) | Phase::ChangedKey { .. }
        );
        let request = asking.then(|| session.attempt());
        if request != self.asked {
            self.asked = request;
            self.wants_keyboard = request.is_some();
        }
        cx.notify();
    }

    /// The tab has come to the front.
    pub(crate) fn bring_forward(&mut self, cx: &mut Context<Self>) {
        self.wants_keyboard = self.asked.is_some();
        cx.notify();
    }

    fn dialog(&self, title: &'static str, cx: &Context<Self>) -> Dialog {
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(Cancelled));
        });
        match self.session.read(cx).way_note() {
            Some(note) => dialog.child(way_note(note, cx)),
            None => dialog,
        }
    }

    fn leave(label: &'static str, kind: ButtonKind, cx: &Context<Self>) -> ActionButton {
        ActionButton::new("leave", label, kind)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Cancelled)))
    }

    fn unknown(&self, name: &str, key: &HostKey, cx: &Context<Self>) -> Dialog {
        let (body, label) = if key.is_certificate() {
            let label = strings::CERTIFICATE_LABEL.into();
            (strings::UNKNOWN_CERTIFICATE_BODY, label)
        } else {
            let label = strings::fingerprint_label(&algorithm(key));
            (strings::UNKNOWN_BODY, label)
        };
        let blocks = vec![text(body.get()), fingerprint(label, &key.fingerprint, cx)];
        let session = self.session.clone();
        let trust = ActionButton::new("trust", strings::TRUST_AND_CONNECT, ButtonKind::Primary)
            .on_click(move |_, _, cx| session.update(cx, Session::trust));
        let heading = strings::unknown_title(name);
        self.dialog(strings::UNKNOWN_SERVER.get(), cx)
            .width(UNKNOWN_WIDTH)
            .child(message(MessageKind::Question, heading, blocks, cx))
            .buttons([
                trust,
                Self::leave(strings::CANCEL.get(), ButtonKind::Secondary, cx),
            ])
    }

    fn changed(
        &self,
        name: &str,
        (previous, presented, confirmed): (&Previous, &HostKey, bool),
        cx: &Context<Self>,
    ) -> Dialog {
        let ticking = self.session.clone();
        let check = CheckRow::new(
            "checked-key",
            strings::CHECKED_FINGERPRINT,
            confirmed,
            move |_, _, cx| ticking.update(cx, Session::toggle_confirmed),
        );
        let (body, heading, accept) = change_wording(name, previous, presented);
        let blocks = vec![
            text(body),
            shown_before(previous, cx),
            fingerprint(strings::REPORTED_NOW.into(), &presented.fingerprint, cx),
            check.into_any_element(),
        ];
        let session = self.session.clone();
        let accept = ActionButton::new("trust", accept, ButtonKind::Secondary)
            .enabled(confirmed)
            .on_click(move |_, _, cx| session.update(cx, Session::trust));
        // Staying away is the main button: accepting a changed key is the exception.
        self.dialog(strings::CONNECTION_STOPPED.get(), cx)
            .width(CHANGED_WIDTH)
            .child(message(MessageKind::Warning, heading, blocks, cx))
            .buttons([
                accept,
                Self::leave(strings::STAY_DISCONNECTED.get(), ButtonKind::Primary, cx),
            ])
    }
}

/// The explanation, the heading and the button that accepts, for what has changed.
fn change_wording(
    name: &str,
    previous: &Previous,
    presented: &HostKey,
) -> (&'static str, String, &'static str) {
    if matches!(previous, Previous::Certificate { .. }) {
        (
            strings::LOST_CERTIFICATE_BODY.get(),
            strings::lost_certificate_title(name),
            strings::ACCEPT_NEW_CERTIFICATE.get(),
        )
    } else if presented.is_certificate() {
        (
            strings::CHANGED_CERTIFICATE_BODY.get(),
            strings::changed_certificate_title(name),
            strings::ACCEPT_NEW_CERTIFICATE.get(),
        )
    } else {
        (
            strings::CHANGED_BODY.get(),
            strings::changed_title(name),
            strings::ACCEPT_NEW_KEY.get(),
        )
    }
}

/// What the server showed until now, and since when.
fn shown_before(previous: &Previous, cx: &App) -> AnyElement {
    let day = |since| format::day(since, crate::model::now(), &TimeZone::system());
    match previous {
        Previous::Key(known) => {
            let label = strings::known_since(&day(known.since));
            fingerprint(label, &known.key.fingerprint, cx)
        }
        Previous::Certificate { since } => div()
            .child(strings::certified_since(&day(*since)))
            .into_any_element(),
    }
}

impl Render for KeyQuestion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.wants_keyboard) {
            let focus = self.focus.clone();
            // After this frame, so that the dialog is there to take the keyboard.
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
        let session = self.session.read(cx);
        let name = session.asking().map(|server| server.name.clone());
        let Some(name) = name else {
            return div();
        };
        let dialog = match session.phase().clone() {
            Phase::UnknownKey(key) => self.unknown(&name, &key, cx),
            Phase::ChangedKey {
                previous,
                presented,
                confirmed,
            } => self.changed(&name, (&previous, &presented, confirmed), cx),
            _ => return div(),
        };
        div().absolute().inset_0().child(dialog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_fingerprint_breaks_between_bytes() {
        let long = ["AB"; 32].join(":");

        let lines = in_lines(&long);

        let first = format!("{}:", ["AB"; 16].join(":"));
        assert_eq!(lines.lines().next(), Some(first.as_str()));
        assert_eq!(lines.replace('\n', ""), long);
        assert_eq!(in_lines("SHA256:abc"), "SHA256:abc");
    }
}

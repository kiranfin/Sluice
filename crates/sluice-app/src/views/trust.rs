//! The two questions about a server's key: a new one, and a changed one.

use gpui_kit::{
    AnyElement, App, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{HostKey, KnownHost};

use crate::{
    components::{ActionButton, ButtonKind, CheckRow, fingerprint_box},
    format,
    model::{Phase, Session},
    strings, theme,
};

/// What the user can do on the page; `leave` returns to the server list.
type Leave = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// The page for the current phase, or `None` if there is no question about a key.
pub(super) fn trust_page(session: &Entity<Session>, leave: Leave, cx: &App) -> Option<AnyElement> {
    let name: SharedString = session.read(cx).server(cx)?.name.clone().into();
    match session.read(cx).phase() {
        Phase::UnknownKey(key) => Some(unknown(&name, key, session.clone(), leave, cx)),
        Phase::ChangedKey {
            known,
            presented,
            confirmed,
        } => Some(changed(
            &name,
            (known, presented, *confirmed),
            session.clone(),
            leave,
            cx,
        )),
        _ => None,
    }
}

/// `ssh-ed25519` as people call it.
fn algorithm(key: &HostKey) -> String {
    key.algorithm
        .trim_start_matches("ssh-")
        .split('-')
        .next()
        .unwrap_or_default()
        .to_uppercase()
}

fn page(heading: AnyElement, content: Vec<AnyElement>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .id("trust")
        .size_full()
        .overflow_y_scroll()
        .rounded(px(20.))
        .bg(c.panel)
        .p(px(32.))
        .flex()
        .justify_center()
        .items_center()
        .child(
            div()
                .w(px(560.))
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(heading)
                .children(content),
        )
        .into_any_element()
}

fn heading(text: String, bad: bool, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .text_size(px(26.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if bad { c.bad } else { c.text })
        .child(text)
        .into_any_element()
}

fn fingerprint(label: String, value: &str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().text_color(muted).child(label))
        .child(fingerprint_box(value.to_owned(), cx))
        .into_any_element()
}

fn buttons(children: [ActionButton; 2]) -> AnyElement {
    div()
        .flex()
        .gap(px(8.))
        .mt(px(6.))
        .children(children)
        .into_any_element()
}

fn unknown(
    name: &str,
    key: &HostKey,
    session: Entity<Session>,
    leave: Leave,
    cx: &App,
) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let body = div()
        .text_size(px(15.))
        .text_color(muted)
        .child(strings::UNKNOWN_BODY)
        .into_any_element();
    let shown = fingerprint(
        strings::fingerprint_label(&algorithm(key)),
        &key.fingerprint,
        cx,
    );
    let trust = ActionButton::new("trust", strings::TRUST_AND_CONNECT, ButtonKind::Primary)
        .on_click(move |_, _, cx| session.update(cx, Session::trust));
    let cancel = ActionButton::new("leave", strings::CANCEL, ButtonKind::Quiet)
        .on_click(move |_, window, cx| leave(window, cx));
    page(
        heading(strings::unknown_title(name), false, cx),
        vec![body, shown, buttons([trust, cancel])],
        cx,
    )
}

fn changed(
    name: &str,
    (known, presented, confirmed): (&KnownHost, &HostKey, bool),
    session: Entity<Session>,
    leave: Leave,
    cx: &App,
) -> AnyElement {
    let body = div()
        .text_size(px(15.))
        .child(strings::CHANGED_BODY)
        .into_any_element();
    let since = format::day(known.since, crate::model::now(), &TimeZone::system());
    let old = fingerprint(strings::known_since(&since), &known.key.fingerprint, cx);
    let new = fingerprint(strings::REPORTED_NOW.to_owned(), &presented.fingerprint, cx);
    let ticking = session.clone();
    let check = CheckRow::new(
        "checked-key",
        strings::CHECKED_FINGERPRINT,
        confirmed,
        move |_, _, cx| ticking.update(cx, Session::toggle_confirmed),
    )
    .into_any_element();
    let stay = ActionButton::new("leave", strings::STAY_DISCONNECTED, ButtonKind::Primary)
        .on_click(move |_, window, cx| leave(window, cx));
    let accept = ActionButton::new("trust", strings::ACCEPT_NEW_KEY, ButtonKind::Quiet)
        .enabled(confirmed)
        .on_click(move |_, _, cx| session.update(cx, Session::trust));
    page(
        heading(strings::changed_title(name), true, cx),
        vec![body, old, new, check, buttons([stay, accept])],
        cx,
    )
}

//! The parts that need some made up content around them.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, ScrollHandle, Styled as _, div, px,
};

use crate::{
    components::{
        MessageKind, TabActions, TabItem, TabSign, form_row, message, path_box, tab_strip,
    },
    strings, theme,
};

/// One tab for every sign it can carry.
pub(super) fn tabs(cx: &App) -> AnyElement {
    let samples = [
        ("web-01", None, TabSign::Live),
        ("web-01", Some(2), TabSign::Busy),
        ("staging", None, TabSign::Question),
        ("backup", None, TabSign::Offline),
        (strings::NEW_TAB, None, TabSign::Empty),
    ];
    let items = samples
        .into_iter()
        .enumerate()
        .map(|(index, (label, number, sign))| TabItem {
            label: label.into(),
            number,
            sign,
            state: strings::NO_SERVER_CHOSEN.into(),
            current: index == 0,
        })
        .collect();
    let actions = TabActions {
        show: Box::new(|_, _, _| {}),
        close: Box::new(|_, _, _| {}),
        menu: Box::new(|_, _, _, _| {}),
        close_label: strings::CLOSE_TAB.into(),
    };
    let bg = theme::current(cx).colors.bg;
    div()
        .mt(px(16.))
        .p(px(6.))
        .rounded(px(11.))
        .bg(bg)
        .child(tab_strip(items, &ScrollHandle::new(), actions, cx))
        .into_any_element()
}

/// The parts of forms and of questions that need a closer look.
pub(super) fn dialog_parts(cx: &App) -> AnyElement {
    let folder = form_row(
        strings::FIELD_LOCAL_DIR,
        div().flex().child(path_box(None, strings::HOME_FOLDER, cx)),
    );
    let explained = vec![div().child(strings::UNKNOWN_BODY).into_any_element()];
    let question = message(
        MessageKind::Question,
        strings::unknown_title("web-01"),
        explained,
        cx,
    );
    let warning = message(
        MessageKind::Warning,
        strings::changed_title("web-01"),
        Vec::new(),
        cx,
    );
    div()
        .mt(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(folder)
        .child(question)
        .child(warning)
        .into_any_element()
}

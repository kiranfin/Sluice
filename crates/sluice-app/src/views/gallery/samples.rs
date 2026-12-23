//! The parts that need some made up content around them.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, ScrollHandle, Styled as _, div, px,
};
use sluice_core::{Cell, CellColor, Cursor, CursorKind, FileKind, Screenful, Style};

use crate::{
    components::{
        DockTab, GridContent, Hit, KeyState, MessageKind, TabActions, TabItem, TabSign, dock,
        file_icon, form_row, hit_list, key_row, message, path_box, search_button, server_icon,
        tab_strip, terminal_grid,
    },
    strings, theme,
};

/// A line of a shell, in the colors programs like to use.
fn line(parts: &[(&str, CellColor, CellColor)]) -> Vec<Cell> {
    parts
        .iter()
        .flat_map(|&(text, ink, fill)| {
            text.chars().map(move |c| Cell {
                c,
                combining: Vec::new(),
                ink,
                fill,
                style: Style::default(),
                width: 1,
                selected: false,
            })
        })
        .collect()
}

/// The lower area with its tabs, showing an invented shell.
pub(super) fn terminal(cx: &App) -> AnyElement {
    let (text, plain) = (CellColor::Text, CellColor::Background);
    let prompt = ("deploy@web-01", CellColor::Indexed(2), plain);
    let folder = (":/var/www$ ", CellColor::Indexed(4), plain);
    let screen = Screenful {
        rows: vec![
            line(&[prompt, folder, ("nginx -t", text, plain)]),
            line(&[("nginx: configuration file test is successful", text, plain)]),
            line(&[
                ("warning ", CellColor::Indexed(3), plain),
                ("error ", CellColor::Indexed(1), plain),
                (" PID USER ", CellColor::Background, CellColor::Indexed(6)),
            ]),
            line(&[prompt, folder]),
        ],
        cursor: Some(Cursor {
            row: 3,
            column: 24,
            kind: CursorKind::Block,
        }),
        above: 0,
        history: 0,
    };
    let content = GridContent {
        screen,
        focused: true,
        marked: Vec::new(),
    };
    let tab = |id, label: &str, selected| DockTab::new(id, label.to_owned(), selected, |_, _| {});
    let tabs = vec![
        tab("sample-transfers", &strings::transfers_tab(2), false),
        tab("sample-terminal", strings::TERMINAL, true),
    ];
    let body = div()
        .size_full()
        .px(px(16.))
        .pt(px(2.))
        .child(terminal_grid(content, |_, _, _| {}));
    div()
        .mt(px(16.))
        .h(px(130.))
        .rounded(px(11.))
        .bg(theme::current(cx).colors.bg)
        .p(px(6.))
        .child(dock(tabs, Vec::new(), body.into_any_element(), cx))
        .into_any_element()
}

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

/// The field that opens the search, what it finds and the lines of the shortcuts.
pub(super) fn search_parts(cx: &App) -> AnyElement {
    let hit = |icon, label: &'static str, place: &'static str| Hit {
        icon,
        label: label.into(),
        place: place.into(),
    };
    let hits = vec![
        hit(
            file_icon(FileKind::Code, cx),
            "index.html",
            strings::THIS_PC,
        ),
        hit(server_icon(1, cx), "web-01", strings::HIT_SERVER),
    ];
    let button = search_button(
        "sample-search",
        strings::SEARCH,
        Some("Strg+K".into()),
        |_, _, _| {},
    );
    let found = hit_list(
        hits,
        0,
        &ScrollHandle::new(),
        strings::SEARCH_EMPTY,
        |_, _, _| {},
        cx,
    );
    let states = [
        (strings::UPLOAD, KeyState::Set("Strg+U".into())),
        (
            strings::DOWNLOAD,
            KeyState::Listening(strings::PRESS_KEYS.into()),
        ),
        (strings::IMPORT, KeyState::Unset(strings::NO_KEYS.into())),
        (strings::SELECT_ALL, KeyState::Fixed("Strg+A".into())),
    ];
    let keys = states
        .into_iter()
        .enumerate()
        .map(|(index, (label, state))| {
            key_row(("sample-key", index), label, state, |_, _, _| {}, cx)
        });
    let panel = theme::current(cx).colors.panel;
    div()
        .mt(px(16.))
        .flex()
        .gap(px(16.))
        .child(
            div()
                .w(px(360.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().flex().child(button))
                .child(found),
        )
        .child(div().flex_1().min_w_0().bg(panel).children(keys))
        .into_any_element()
}

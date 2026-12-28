//! Every key there is, in groups, read from the same tables as the menus and the settings.

use gpui_kit::{App, SharedString};
use sluice_core::Chord;

use crate::{
    strings::{self, Text},
    views::{
        editor::{FIND, GO_TO, REPLACE, SAVE},
        files::Command,
        keys::{self, Action, PREVIOUS_TAB, TerminalKey},
    },
};

/// What something does, and its keys as text.
pub(super) type Row = (SharedString, SharedString);

/// A heading and what stands below it.
pub(super) type Group = (Text, Vec<Row>);

/// A line for keys that cannot be changed.
fn fixed(does: Text, chords: &[Chord]) -> Row {
    let keys: Vec<SharedString> = chords.iter().map(keys::label).collect();
    (does.into(), keys.join(", ").into())
}

/// A line for a key with Alt, which a [`Chord`] cannot hold and which cannot be changed.
fn with_alt(does: Text, key: &'static str) -> Row {
    let key = keys::label(&Chord::plain(key));
    (does.into(), format!("Alt+{key}").into())
}

/// A key held with Shift only, to show it.
fn shifted(key: &str) -> Chord {
    Chord::pressed(key, false, true)
}

fn bound(label: Text, keys: Option<SharedString>) -> Row {
    let label = label.get().trim_end_matches(" …").into();
    (label, keys.unwrap_or_else(|| strings::NO_KEYS.into()))
}

fn window(cx: &App) -> Vec<Row> {
    let actions = Action::ALL.into_iter();
    let mut rows: Vec<Row> = actions
        .map(|action| bound(action.label(), keys::listed(&action.binding(), cx)))
        .collect();
    rows.extend([
        fixed(strings::KEY_DOES_PREVIOUS_TAB, &[PREVIOUS_TAB]),
        fixed(
            strings::KEY_DOES_NEXT_STOP,
            &[Chord::plain("tab"), shifted("tab")],
        ),
        fixed(strings::KEY_DOES_CANCEL, &[Chord::plain("escape")]),
        (strings::QUIT.into(), keys::QUIT_KEYS.into()),
    ]);
    rows
}

fn files(cx: &App) -> Vec<Row> {
    let commands = Command::ALL.into_iter();
    let mut rows: Vec<Row> = commands
        .map(|command| bound(command.label(), keys::listed(&command.binding(), cx)))
        .collect();
    let plain = Chord::plain;
    rows.extend([
        fixed(strings::KEY_DOES_OPEN, &[plain("enter")]),
        fixed(strings::KEY_DOES_FOLDER_UP, &[plain("backspace")]),
        with_alt(strings::KEY_DOES_GO_BACK, "left"),
        with_alt(strings::KEY_DOES_GO_FORWARD, "right"),
        fixed(
            strings::KEY_DOES_MOVE,
            &["up", "down", "home", "end", "pageup", "pagedown"].map(plain),
        ),
        fixed(strings::KEY_DOES_EXTEND, &[shifted("up"), shifted("down")]),
        fixed(
            strings::KEY_DOES_ONLY_MOVE,
            &[Chord::ctrl("up"), Chord::ctrl("down")],
        ),
        fixed(strings::KEY_DOES_PICK, &[plain("space")]),
        fixed(strings::KEY_DOES_MENU, &[plain("menu"), shifted("f10")]),
    ]);
    rows
}

fn editor(cx: &App) -> Vec<Row> {
    let mut rows = vec![
        fixed(strings::SAVE, &[SAVE]),
        fixed(strings::FIND_HINT, &[FIND]),
        fixed(strings::KEY_DOES_REPLACE, &[REPLACE]),
        fixed(strings::KEY_DOES_GO_TO_LINE, &[GO_TO]),
        fixed(strings::KEY_DOES_UNDO, &[Chord::ctrl("z")]),
        fixed(strings::KEY_DOES_REDO, &[Chord::ctrl("y")]),
        fixed(strings::KEY_DOES_PUT_AWAY, &[Chord::plain("escape")]),
    ];
    let tabs = [Action::Editor, Action::CloseTab, Action::NextTab];
    rows.extend(tabs.map(|action| bound(action.label(), action.written(cx))));
    rows
}

fn preview() -> Vec<Row> {
    let plain = Chord::plain;
    vec![
        fixed(strings::KEY_DOES_TURN, &[plain("left"), plain("right")]),
        fixed(strings::KEY_DOES_FIT, &[plain("0")]),
        fixed(strings::KEY_DOES_ACTUAL_SIZE, &[plain("1")]),
        fixed(strings::KEY_DOES_ZOOM, &[plain("+"), plain("-")]),
        fixed(strings::EDIT_AS_TEXT, &[plain("f4")]),
    ]
}

fn terminal(cx: &App) -> Vec<Row> {
    let own = TerminalKey::ALL.into_iter();
    let mut rows: Vec<Row> = own.map(|key| fixed(key.label(), &[key.keys()])).collect();
    // The keys that lead out of the shell again.
    let out = [Action::Terminal, Action::DetachTerminal, Action::NextTab];
    rows.extend(out.map(|action| bound(action.label(), keys::listed(&action.binding(), cx))));
    rows
}

/// The groups with what of them contains `filter`, in name or keys.
pub(super) fn groups(filter: &str, cx: &App) -> Vec<Group> {
    let all = [
        (strings::KEYS_FOR_WINDOW, window(cx)),
        (strings::KEYS_FOR_FILES, files(cx)),
        (strings::OVERVIEW_EDITOR, editor(cx)),
        (strings::PREVIEW, preview()),
        (strings::TERMINAL, terminal(cx)),
    ];
    let wanted = filter.trim().to_lowercase();
    let fits = |row: &Row| {
        [&row.0, &row.1]
            .iter()
            .any(|text| text.to_lowercase().contains(&wanted))
    };
    all.into_iter()
        .map(|(title, rows)| (title, rows.into_iter().filter(fits).collect::<Vec<_>>()))
        .filter(|(_, rows)| !rows.is_empty())
        .collect()
}

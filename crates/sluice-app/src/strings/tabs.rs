//! Texts of the tabs.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Name of a tab without a server, also the menu entry and button that open one.
pub const NEW_TAB: Text = Text::new("Neuer Tab", "New tab");
/// Menu entry and button.
pub const CLOSE_TAB: Text = Text::new("Tab schließen", "Close tab");
/// Menu entry.
pub const NEXT_TAB: Text = Text::new("Nächster Tab", "Next tab");
/// Line of the key overview and the settings.
pub const MOVE_TAB_LEFT: Text = Text::new("Tab nach links schieben", "Move tab left");
/// Line of the key overview and the settings.
pub const MOVE_TAB_RIGHT: Text = Text::new("Tab nach rechts schieben", "Move tab right");
/// Menu entry of a tab.
pub const DUPLICATE_TAB: Text = Text::new("Tab duplizieren", "Duplicate tab");
/// Menu entry of a server.
pub const CONNECT_NEW_TAB: Text = Text::new("In neuem Tab verbinden", "Connect in new tab");
/// Menu entry of a server.
pub const EDIT_SERVER: Text = Text::new("Server bearbeiten", "Edit server");
/// Tooltip of an empty tab.
pub const NO_SERVER_CHOSEN: Text = Text::new("Noch kein Server gewählt", "No server chosen yet");
/// Asked before closing a tab that is changing something.
pub const CLOSE_WHILE_CHANGING: Text = Text::new(
    "Auf dem Server läuft noch eine Änderung. Nach dem \
    Schließen wird sie vielleicht nicht zu Ende geführt, und du erfährst nicht, ob sie \
    gelungen ist.",
    "A change is still running on the server. If you close, it may not be finished, and you \
     won't find out whether it worked.",
);

/// Asked before closing the last tab of a server that is still transferring.
#[must_use]
pub fn close_while_transferring(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Übertragung läuft noch. Beim Schließen bricht Sluice sie ab.".to_owned(),
        (German, _) => {
            format!("{count} Übertragungen laufen noch. Beim Schließen bricht Sluice sie ab.")
        }
        (English, 1) => "1 transfer is still running. Sluice stops it when you close.".to_owned(),
        (English, _) => {
            format!("{count} transfers are still running. Sluice stops them when you close.")
        }
    }
}

/// Heading of that question.
#[must_use]
pub fn close_title(tab: &str) -> String {
    match language() {
        German => format!("{tab} schließen?"),
        English => format!("Close {tab}?"),
    }
}

/// What a tab is connected to and what goes on in it, for its tooltip.
#[must_use]
pub fn tab_state(account: &str, folder: Option<&str>, running: usize) -> String {
    let language = language();
    let connection = match (language, folder) {
        (German, Some("")) => "verbunden".to_owned(),
        (German, Some(folder)) => format!("verbunden, {folder}"),
        (German, None) => "nicht verbunden".to_owned(),
        (English, Some("")) => "connected".to_owned(),
        (English, Some(folder)) => format!("connected, {folder}"),
        (English, None) => "not connected".to_owned(),
    };
    let transfers = match (language, running) {
        (_, 0) => String::new(),
        (German, 1) => ", 1 Übertragung läuft".to_owned(),
        (German, count) => format!(", {count} Übertragungen laufen"),
        (English, 1) => ", 1 transfer running".to_owned(),
        (English, count) => format!(", {count} transfers running"),
    };
    format!("{account}, {connection}{transfers}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_says_what_goes_on_in_it() {
        assert_eq!(
            tab_state("deploy@web.test", Some("/srv"), 2),
            "deploy@web.test, verbunden, /srv, 2 Übertragungen laufen"
        );
        assert_eq!(
            tab_state("deploy@web.test", None, 0),
            "deploy@web.test, nicht verbunden"
        );
    }
}

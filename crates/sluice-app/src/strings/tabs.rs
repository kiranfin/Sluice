//! Texts of the tabs.

/// Name of a tab without a server, also the menu entry and button that open one.
pub const NEW_TAB: &str = "Neuer Tab";
/// Menu entry and button.
pub const CLOSE_TAB: &str = "Tab schließen";
/// Menu entry.
pub const NEXT_TAB: &str = "Nächster Tab";
/// Menu entry of a tab.
pub const DUPLICATE_TAB: &str = "Tab duplizieren";
/// Menu entry of a server.
pub const CONNECT_NEW_TAB: &str = "In neuem Tab verbinden";
/// Menu entry of a server.
pub const EDIT_SERVER: &str = "Server bearbeiten";
/// Shortcut as written in menus and tooltips.
pub const KEY_NEW_TAB: &str = "Strg+T";
/// Shortcut as written in menus.
pub const KEY_CLOSE_TAB: &str = "Strg+W";
/// Shortcut as written in menus.
pub const KEY_NEXT_TAB: &str = "Strg+Tab";
/// Tooltip of an empty tab.
pub const NO_SERVER_CHOSEN: &str = "Noch kein Server gewählt";
/// Asked before closing a tab that is changing something.
pub const CLOSE_WHILE_CHANGING: &str = "Auf dem Server läuft noch eine Änderung. Nach dem \
    Schließen wird sie vielleicht nicht zu Ende geführt, und du erfährst nicht, ob sie \
    gelungen ist.";

/// Asked before closing the last tab of a server that is still transferring.
#[must_use]
pub fn close_while_transferring(count: usize) -> String {
    let running = if count == 1 {
        "1 Übertragung läuft".to_owned()
    } else {
        format!("{count} Übertragungen laufen")
    };
    format!("{running} noch. Beim Schließen bricht Sluice sie ab.")
}

/// Heading of that question.
#[must_use]
pub fn close_title(tab: &str) -> String {
    format!("{tab} schließen?")
}

/// What a tab is connected to and what goes on in it, for its tooltip.
#[must_use]
pub fn tab_state(account: &str, folder: Option<&str>, running: usize) -> String {
    let connection = match folder {
        Some("") => "verbunden".to_owned(),
        Some(folder) => format!("verbunden, {folder}"),
        None => "nicht verbunden".to_owned(),
    };
    let transfers = match running {
        0 => String::new(),
        1 => ", 1 Übertragung läuft".to_owned(),
        count => format!(", {count} Übertragungen laufen"),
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

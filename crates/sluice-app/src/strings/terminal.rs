//! Texts of the terminal.

/// Tab of the lower area, toolbar button and menu entry.
pub const TERMINAL: &str = "Terminal";
/// While the shell starts.
pub const SHELL_OPENING: &str = "Shell wird geöffnet …";
/// After `exit`, or when the connection of the shell is gone.
pub const SHELL_ENDED: &str = "Die Shell wurde beendet. Enter startet eine neue.";
/// Button after that.
pub const SHELL_NEW: &str = "Neue Shell";

/// Menu entry and overview of keys.
pub const COPY: &str = "Kopieren";
/// Menu entry, overview of keys and button.
pub const PASTE: &str = "Einfügen";

/// Question before a paste with line breaks, by the number of its lines.
#[must_use]
pub fn paste_title(lines: usize) -> String {
    if lines == 1 {
        "Befehl einfügen und ausführen?".to_owned()
    } else {
        format!("{lines} Zeilen einfügen?")
    }
}
/// Why that is asked.
pub const PASTE_BODY: &str =
    "Die Shell kann jede Zeile sofort ausführen, so als hättest du Enter gedrückt.";

/// Below the pasted lines that fit, how many more there are.
#[must_use]
pub fn more_lines(count: usize) -> String {
    if count == 1 {
        "… und 1 weitere Zeile".to_owned()
    } else {
        format!("… und {count} weitere Zeilen")
    }
}

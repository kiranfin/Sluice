//! Texts of the terminal.

/// Tab of the lower area, toolbar button and menu entry.
pub const TERMINAL: &str = "Terminal";
/// While the shell starts.
pub const SHELL_OPENING: &str = "Shell wird geöffnet …";
/// After `exit`, or when the connection of the shell is gone.
pub const SHELL_ENDED: &str = "Die Shell wurde beendet. Enter startet eine neue.";
/// Menu entry.
pub const TERMINAL_HERE: &str = "Terminal hier öffnen";
/// Said when the line was typed into a shell that already runs.
pub const CD_TYPED: &str =
    "Das Terminal läuft schon. Der Befehl steht da, abgeschickt wird er erst mit Enter.";
/// Said when the name of a folder cannot be typed.
pub const CD_UNWRITABLE: &str =
    "Der Ordnername enthält Steuerzeichen und kann nicht in die Shell geschrieben werden.";
/// Written above a shell that could not start in the folder that was asked for.
pub const SHELL_OUTSIDE_FOLDER: &str =
    "Der Ordner ließ sich nicht öffnen, die Shell startet im Benutzerordner.";
/// Button after that.
pub const SHELL_NEW: &str = "Neue Shell";
/// In a terminal window whose connection is gone.
pub const SHELL_NOT_CONNECTED: &str =
    "Nicht verbunden. Nach dem Verbinden startet hier eine neue Shell.";

/// Menu entry, and what keys can be given to.
pub const DETACH_TERMINAL: &str = "Terminal in eigenem Fenster";
/// Button and menu entry of the terminal itself.
pub const DETACH: &str = "In eigenem Fenster öffnen";
/// Button and menu entry that bring a terminal window back into the main one.
pub const DOCK: &str = "Andocken";

/// Value of the setting that says where the terminal is.
pub const PLACE_BOTTOM: &str = "Unten";
/// The same.
pub const PLACE_LEFT: &str = "Links";
/// The same.
pub const PLACE_RIGHT: &str = "Rechts";
/// Button and menu entry that move the terminal below the files.
pub const TERMINAL_BELOW: &str = "Unten anzeigen";
/// Button and menu entry that move the terminal to the left side.
pub const TERMINAL_LEFT: &str = "Links anzeigen";
/// Button and menu entry that move the terminal to the right side.
pub const TERMINAL_RIGHT: &str = "Rechts anzeigen";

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

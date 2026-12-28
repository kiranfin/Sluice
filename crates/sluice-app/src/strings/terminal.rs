//! Texts of the terminal.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Tab of the lower area, toolbar button and menu entry.
pub const TERMINAL: Text = Text::new("Terminal", "Terminal");
/// While the shell starts.
pub const SHELL_OPENING: Text = Text::new("Shell wird geöffnet …", "Opening the shell …");
/// After `exit`, or when the connection of the shell is gone.
pub const SHELL_ENDED: Text = Text::new(
    "Die Shell wurde beendet. Enter startet eine neue.",
    "The shell has ended. Enter starts a new one.",
);
/// Menu entry.
pub const TERMINAL_HERE: Text = Text::new("Terminal hier öffnen", "Open terminal here");
/// Said when the line was typed into a shell that already runs.
pub const CD_TYPED: Text = Text::new(
    "Das Terminal läuft schon. Der Befehl steht da, abgeschickt wird er erst mit Enter.",
    "The terminal is already running. The command is there, it is only sent with Enter.",
);
/// Said when the name of a folder cannot be typed.
pub const CD_UNWRITABLE: Text = Text::new(
    "Der Ordnername enthält Steuerzeichen und kann nicht in die Shell geschrieben werden.",
    "The folder name contains control characters and can't be written into the shell.",
);
/// Written above a shell that could not start in the folder that was asked for.
pub const SHELL_OUTSIDE_FOLDER: Text = Text::new(
    "Der Ordner ließ sich nicht öffnen, die Shell startet im Benutzerordner.",
    "The folder couldn't be opened, the shell starts in the user folder.",
);
/// Button after that.
pub const SHELL_NEW: Text = Text::new("Neue Shell", "New shell");
/// In a terminal window whose connection is gone.
pub const SHELL_NOT_CONNECTED: Text = Text::new(
    "Nicht verbunden. Nach dem Verbinden startet hier eine neue Shell.",
    "Not connected. A new shell starts here after connecting.",
);

/// Menu entry, and what keys can be given to.
pub const DETACH_TERMINAL: Text =
    Text::new("Terminal in eigenem Fenster", "Terminal in its own window");
/// Button and menu entry of the terminal itself.
pub const DETACH: Text = Text::new("In eigenem Fenster öffnen", "Open in its own window");
/// Button and menu entry that bring a terminal window back into the main one.
pub const DOCK: Text = Text::new("Andocken", "Dock");

/// Value of the setting that says where the terminal is.
pub const PLACE_BOTTOM: Text = Text::new("Unten", "Bottom");
/// The same.
pub const PLACE_LEFT: Text = Text::new("Links", "Left");
/// The same.
pub const PLACE_RIGHT: Text = Text::new("Rechts", "Right");
/// Button and menu entry that move the terminal below the files.
pub const TERMINAL_BELOW: Text = Text::new("Unten anzeigen", "Show below");
/// Button and menu entry that move the terminal to the left side.
pub const TERMINAL_LEFT: Text = Text::new("Links anzeigen", "Show on the left");
/// Button and menu entry that move the terminal to the right side.
pub const TERMINAL_RIGHT: Text = Text::new("Rechts anzeigen", "Show on the right");

/// Menu entry and overview of keys.
pub const COPY: Text = Text::new("Kopieren", "Copy");
/// Menu entry, overview of keys and button.
pub const PASTE: Text = Text::new("Einfügen", "Paste");
/// Menu entry of a text field.
pub const CUT: Text = Text::new("Ausschneiden", "Cut");

/// Question before a paste with line breaks, by the number of its lines.
#[must_use]
pub fn paste_title(lines: usize) -> String {
    match (language(), lines) {
        (German, 1) => "Befehl einfügen und ausführen?".to_owned(),
        (German, _) => format!("{lines} Zeilen einfügen?"),
        (English, 1) => "Paste the command and run it?".to_owned(),
        (English, _) => format!("Paste {lines} lines?"),
    }
}
/// Why that is asked.
pub const PASTE_BODY: Text = Text::new(
    "Die Shell kann jede Zeile sofort ausführen, so als hättest du Enter gedrückt.",
    "The shell can run every line at once, as if you had pressed Enter.",
);

/// Below the pasted lines that fit, how many more there are.
#[must_use]
pub fn more_lines(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "… und 1 weitere Zeile".to_owned(),
        (German, _) => format!("… und {count} weitere Zeilen"),
        (English, 1) => "… and 1 more line".to_owned(),
        (English, _) => format!("… and {count} more lines"),
    }
}

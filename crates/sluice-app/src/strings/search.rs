//! Texts of the search.

use super::Text;

/// Heading of the dialog, menu entry and the field in the toolbar.
pub const SEARCH: Text = Text::new("Suchen", "Search");
/// Greyed out in the empty field.
pub const SEARCH_HINT: Text = Text::new("Datei, Server oder Befehl", "File, server or command");
/// When nothing fits.
pub const SEARCH_EMPTY: Text = Text::new(
    "Nichts gefunden. Prüfe die Schreibweise oder such nach einem Teil des Namens.",
    "Nothing found. Check the spelling or search for part of the name.",
);
/// Where a hit is: it is a command.
pub const HIT_COMMAND: Text = Text::new("Befehl", "Command");
/// Where a hit is: it is a saved server.
pub const HIT_SERVER: Text = Text::new("Server", "Server");

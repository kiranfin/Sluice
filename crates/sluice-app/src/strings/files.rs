//! Texts of the file view and its errors.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Shown while logging in.
pub const CONNECTING: Text = Text::new("Verbindet …", "Connecting …");
/// Shown when the connection did not work.
pub const NOT_CONNECTED: Text = Text::new("Nicht verbunden", "Not connected");
/// Server side while no server is chosen.
pub const CHOOSE_CONNECTION: Text = Text::new(
    "Womit möchtest du dich verbinden?",
    "What do you want to connect to?",
);
/// Server side before the first server.
pub const NO_SERVERS: Text = Text::new("Noch kein Server.", "No server yet.");
/// What to do on the first start, in the empty list of the server management.
pub const FIRST_SERVER: Text = Text::new(
    "Füll rechts das Formular aus oder übernimm unten deine Server aus FileZilla.",
    "Fill in the form on the right, or import your servers from FileZilla below.",
);
/// Connects again to the server that was left.
#[must_use]
pub fn connect_to(name: &str) -> String {
    match language() {
        German => format!("Mit {name} verbinden"),
        English => format!("Connect to {name}"),
    }
}

/// Column heading and sort button.
pub const COLUMN_NAME: Text = Text::new("Name", "Name");
/// Column heading and sort button.
pub const COLUMN_MODIFIED: Text = Text::new("Geändert", "Modified");
/// Column heading and sort button.
pub const COLUMN_SIZE: Text = Text::new("Größe", "Size");
/// Column heading.
pub const COLUMN_STATUS: Text = Text::new("Status", "Status");
/// Button above a column.
pub const PARENT_FOLDER: Text = Text::new("Übergeordneter Ordner", "Parent folder");
/// Menu entry.
pub const CHOOSE_LOCAL_FOLDER: Text = Text::new(
    "Ordner auf diesem PC wählen …",
    "Choose a folder on this PC …",
);
/// Menu entry.
pub const SELECT_ALL: Text = Text::new("Alles auswählen", "Select all");
/// Menu entry.
pub const DESELECT: Text = Text::new("Auswahl aufheben", "Clear selection");
/// Toolbar button and menu entry.
pub const REFRESH: Text = Text::new("Aktualisieren", "Refresh");
/// Toggle for dot files and Windows hidden files.
pub const SHOW_HIDDEN: Text = Text::new("Versteckte Dateien", "Hidden files");
/// Picks another local folder.
pub const CHOOSE_FOLDER: Text = Text::new("Ordner wählen", "Choose folder");
/// Shown in place of a folder the user stopped waiting for.
pub const GIVEN_UP: Text = Text::new("Abgebrochen.", "Cancelled.");
/// Shown while a folder is read.
pub const LOADING: Text = Text::new("Lädt …", "Loading …");
/// Shown in a folder without entries.
pub const EMPTY_FOLDER: Text = Text::new("Dieser Ordner ist leer.", "This folder is empty.");
/// A folder that is not there.
pub const NO_SUCH_FOLDER: Text =
    Text::new("Diesen Ordner gibt es nicht.", "This folder doesn't exist.");
/// Title over a typed folder that cannot be read.
pub const FOLDER_NOT_OPENED: Text = Text::new(
    "Der Ordner lässt sich nicht öffnen.",
    "The folder can't be opened.",
);
/// Below the title for a typed folder that is not there.
#[must_use]
pub fn folder_not_found(path: &str) -> String {
    match language() {
        German => format!("{path} wurde nicht gefunden. Prüfe die Schreibweise."),
        English => format!("{path} was not found. Check the spelling."),
    }
}
/// Menu entry that turns the path into a field.
pub const TYPE_PATH: Text = Text::new("Pfad eingeben …", "Type a path …");
/// Menu entry that opens the field above the list.
pub const FILTER_LIST: Text = Text::new("Liste filtern", "Filter list");
/// Grey text in that field.
pub const FILTER_HINT: Text = Text::new("Liste filtern", "Filter list");
/// Button behind that field.
pub const CLOSE_FILTER: Text = Text::new("Filter schließen (Esc)", "Close filter (Esc)");
/// Shown in place of a list the filter leaves nothing of.
pub const NOTHING_MATCHES: Text =
    Text::new("Nichts passt zum Filter.", "Nothing matches the filter.");
/// Button below that.
pub const CLEAR_FILTER: Text = Text::new("Filter löschen", "Clear filter");
/// How many entries the filter found.
#[must_use]
pub fn filter_hits(found: usize, all: usize) -> String {
    match language() {
        German => format!("{found} von {all}"),
        English => format!("{found} of {all}"),
    }
}

/// Menu entry.
pub const COPY_PATH: Text = Text::new("Pfad kopieren", "Copy path");
/// The same with several entries selected.
pub const COPY_PATHS: Text = Text::new("Pfade kopieren", "Copy paths");
/// Menu entry.
pub const COPY_SCP: Text = Text::new("scp-Befehl kopieren", "Copy scp command");
/// Said after one path went to the clipboard.
pub const PATH_COPIED: Text = Text::new("Pfad kopiert:", "Path copied:");
/// Said after the command went there.
pub const SCP_COPIED: Text = Text::new("scp-Befehl kopiert:", "scp command copied:");
/// Menu entry.
pub const COPY_WEB: Text = Text::new("Webadresse kopieren", "Copy web address");
/// Said after the address went to the clipboard.
pub const WEB_COPIED: Text = Text::new("Webadresse kopiert:", "Web address copied:");
/// Said after several paths went there.
#[must_use]
pub fn paths_copied(count: usize) -> String {
    match language() {
        German => format!("{count} Pfade kopiert"),
        English => format!("{count} paths copied"),
    }
}
/// Said instead for a name that could do something when pasted.
pub const NOT_COPIED: Text = Text::new(
    "Nicht kopiert: Ein Name enthält Steuerzeichen und könnte beim Einfügen etwas ausführen.",
    "Not copied: a name contains control characters and could run something when pasted.",
);

/// Button next to an error.
pub const RETRY: Text = Text::new("Erneut versuchen", "Try again");
/// Button after the connection dropped.
pub const RECONNECT: Text = Text::new("Neu verbinden", "Reconnect");
/// Fallback when a listing fails in an unexpected way.
pub const FOLDER_FAILED: Text = Text::new(
    "Der Ordner konnte nicht gelesen werden.",
    "The folder couldn't be read.",
);
/// Said by a screen reader for a row that is a folder.
pub const SPOKEN_FOLDER: Text = Text::new("Ordner", "Folder");
/// Said by a screen reader for a file that is normally hidden.
pub const SPOKEN_HIDDEN: Text = Text::new("versteckt", "hidden");

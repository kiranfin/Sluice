//! The overview of the keys: its own words and what the keys that cannot be changed do.

use super::Text;

/// Menu entry and title.
pub const OVERVIEW: Text = Text::new("Tastenkürzel", "Shortcuts");
/// Hint of the field that narrows the list.
pub const OVERVIEW_FILTER: Text = Text::new("Funktion oder Taste", "Function or key");
/// What the overview says when nothing fits.
pub const OVERVIEW_EMPTY: Text = Text::new("Nichts gefunden", "Nothing found");
/// Button that leads to the page of the settings.
pub const OVERVIEW_CHANGE: Text = Text::new("Ändern …", "Change …");
/// Heading of the keys of the editor.
pub const OVERVIEW_EDITOR: Text = Text::new("Editor", "Editor");

/// Moves the keyboard to the files of this PC.
pub const FOCUS_LOCAL: Text = Text::new("Zu diesem PC wechseln", "Go to this PC");
/// Moves the keyboard to the files of the server.
pub const FOCUS_SERVER: Text = Text::new("Zum Server wechseln", "Go to the server");
/// Moves the keyboard to the area below the files.
pub const FOCUS_LOWER: Text = Text::new("Zum unteren Bereich wechseln", "Go to the lower area");

/// What a key that stays does.
pub const KEY_DOES_PREVIOUS_TAB: Text = Text::new("Voriger Tab", "Previous tab");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_NEXT_STOP: Text = Text::new("Nächstes Feld oder Bereich", "Next field or area");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_CANCEL: Text = Text::new("Schließen oder abbrechen", "Close or cancel");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_OPEN: Text = Text::new("Öffnen", "Open");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_FOLDER_UP: Text = Text::new("Ordner darüber", "Folder above");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_GO_BACK: Text =
    Text::new("Zurück zum Ordner davor", "Back to the folder before");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_GO_FORWARD: Text = Text::new("Wieder vor", "Forward again");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_MOVE: Text = Text::new("Durch die Liste gehen", "Move through the list");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_EXTEND: Text = Text::new("Bis dorthin auswählen", "Select up to there");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_ONLY_MOVE: Text = Text::new("Gehen, ohne auszuwählen", "Move without selecting");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_PICK: Text = Text::new(
    "Zeile dazunehmen oder weglassen",
    "Add the row or take it out",
);
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_MENU: Text = Text::new("Kontextmenü", "Context menu");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_REPLACE: Text = Text::new("Ersetzen", "Replace");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_GO_TO_LINE: Text = Text::new("Zu Zeile springen", "Go to line");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_UNDO: Text = Text::new("Rückgängig", "Undo");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_REDO: Text = Text::new("Wiederholen", "Redo");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_PUT_AWAY: Text = Text::new("Editor weglegen", "Put the editor away");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_TURN: Text = Text::new("Voriges oder nächstes Bild", "Previous or next picture");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_FIT: Text = Text::new("Einpassen", "Fit");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_ACTUAL_SIZE: Text = Text::new("Eigene Größe", "Actual size");
/// See [`KEY_DOES_PREVIOUS_TAB`].
pub const KEY_DOES_ZOOM: Text = Text::new("Größer oder kleiner", "Larger or smaller");

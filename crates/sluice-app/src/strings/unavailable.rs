//! Why a tool of the toolbar cannot be used right now.

use super::Text;

/// Before a connection stands.
pub const NEEDS_SERVER: Text = Text::new(
    "Erst mit einem Server verbinden",
    "Connect to a server first",
);
/// While a change or a listing is under way.
pub const NEEDS_END: Text = Text::new(
    "Erst wenn der laufende Vorgang fertig ist",
    "Wait until the running step has finished",
);
/// For what works on the two folders as a pair.
pub const NEEDS_PAIR: Text = Text::new(
    "Die beiden Ordner sind nicht verknüpft",
    "The two folders aren't linked",
);
/// For "upload all" when both sides agree.
pub const NOTHING_PENDING: Text =
    Text::new("Nichts ist neu oder geändert", "Nothing is new or changed");
/// For uploading.
pub const NEEDS_LOCAL: Text = Text::new(
    "Erst links etwas auswählen",
    "Select something on the left first",
);
/// For downloading.
pub const NEEDS_REMOTE: Text = Text::new(
    "Erst rechts etwas auswählen",
    "Select something on the right first",
);
/// For editing without a selection.
pub const NEEDS_FILE: Text = Text::new("Erst eine Datei auswählen", "Select a file first");
/// For editing something that is no text file.
pub const NEEDS_TEXT_FILE: Text = Text::new(
    "Die Auswahl lässt sich nicht als Text bearbeiten",
    "The selection can't be edited as text",
);
/// For renaming.
pub const NEEDS_ONE: Text = Text::new(
    "Erst genau einen Eintrag auswählen",
    "Select one entry first",
);
/// For deleting.
pub const NEEDS_SELECTION: Text = Text::new("Erst etwas auswählen", "Select something first");
/// For a new folder where none can be read.
pub const NEEDS_FOLDER: Text = Text::new(
    "Dieser Ordner lässt sich nicht lesen",
    "This folder can't be read",
);
/// For the terminal.
pub const NEEDS_SHELL: Text = Text::new(
    "Erst mit einem Server per SFTP verbinden",
    "Connect to a server over SFTP first",
);

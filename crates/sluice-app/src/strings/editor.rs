//! Texts of the editor inside Sluice.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// The button that closes the editor once the server has the text.
pub const SAVE_AND_CLOSE: Text = Text::new("Speichern und schließen", "Save and close");
/// Button that tries a download once more.
pub const EDITOR_RETRY: Text = Text::new("Erneut versuchen", "Try again");
/// Button for a file the editor does not take.
pub const EDITOR_DOWNLOAD: Text = Text::new("Herunterladen", "Download");
/// Button for a file the editor does not take.
pub const EDITOR_OUTSIDE: Text = Text::new(
    "Mit externem Programm öffnen",
    "Open with an external program",
);
/// What a file that is not text means for the editor.
pub const NOT_TEXT_BODY: Text = Text::new(
    "Im Editor würde die Datei beschädigt. Du kannst sie \
    herunterladen oder mit einem anderen Programm öffnen.",
    "The editor would damage the file. You can download it or open it with another program.",
);
/// The same for a file of this PC, which is nothing to download.
pub const NOT_TEXT_HERE_BODY: Text = Text::new(
    "Im Editor würde die Datei beschädigt. Du kannst sie mit \
    einem anderen Programm öffnen.",
    "The editor would damage the file. You can open it with another program.",
);
/// Note above a text that is too long to be colored.
pub const NO_COLORS_NOTE: Text = Text::new(
    "Große Datei, darum ohne Farben.",
    "Large file, so without colors.",
);
/// Instead of the file type of a text that is too long to be colored.
pub const NO_COLORS: Text = Text::new("Text ohne Farben", "Plain text");
/// Status of a text that was changed.
pub const UNSAVED: Text = Text::new("Nicht gespeichert", "Not saved");
/// Status while a save is on its way.
pub const SENDING: Text = Text::new("Wird hochgeladen …", "Uploading …");
/// Status while a file of this PC is written.
pub const SAVING: Text = Text::new("Wird gespeichert …", "Saving …");
/// Status of a save that was held back.
pub const NOT_SENT: Text = Text::new("Noch nicht hochgeladen", "Not uploaded yet");
/// Why a save did not reach the copy.
pub const COPY_NOT_WRITTEN: Text = Text::new(
    "Die Datei auf diesem PC ließ sich nicht schreiben.",
    "The file on this PC couldn't be written.",
);

/// The cross of a tab of the editor.
pub const CLOSE_FILE_TIP: Text = Text::new("Datei schließen (Strg+W)", "Close file (Ctrl+W)");
/// The cross of the editor itself.
pub const CLOSE_ALL_TIP: Text = Text::new("Alle Dateien schließen", "Close all files");
/// The button that puts the editor away.
pub const PUT_AWAY_TIP: Text = Text::new("Editor weglegen (Esc)", "Put the editor away (Esc)");

/// What a tab says about its file: it has arrived.
pub const TAB_SAVED: Text = Text::new("gespeichert", "saved");
/// See [`TAB_SAVED`].
pub const TAB_UNSAVED: Text = Text::new("nicht gespeichert", "not saved");
/// See [`TAB_SAVED`].
pub const TAB_SENDING: Text = Text::new("wird hochgeladen", "uploading");
/// See [`TAB_SAVED`].
pub const TAB_LOADING: Text = Text::new("wird geladen", "loading");
/// See [`TAB_SAVED`].
pub const TAB_FAILED: Text = Text::new("nicht angekommen", "did not arrive");
/// See [`TAB_SAVED`].
pub const TAB_NOT_SAVED: Text = Text::new(
    "nicht gespeichert, Speichern ging nicht",
    "not saved, saving didn't work",
);
/// See [`TAB_SAVED`].
pub const TAB_CHANGED_OUTSIDE: Text = Text::new("außerhalb geändert", "changed outside");
/// See [`TAB_SAVED`].
pub const TAB_HELD: Text = Text::new("noch nicht hochgeladen", "not uploaded yet");
/// See [`TAB_SAVED`].
pub const TAB_ASKS: Text = Text::new("wartet auf deine Antwort", "waiting for your answer");

/// Status bar of the editor that is put away.
#[must_use]
pub fn files_in_editor(names: &[&str]) -> String {
    match (language(), names) {
        (German, [name]) => format!("{name} im Editor"),
        (German, _) => format!("{} Dateien im Editor", names.len()),
        (English, [name]) => format!("{name} in the editor"),
        (English, _) => format!("{} files in the editor", names.len()),
    }
}

/// Right after [`files_in_editor`], if any of them has changes.
#[must_use]
pub fn unsaved_in_editor(unsaved: usize) -> String {
    match language() {
        German => format!(", {unsaved} nicht gespeichert"),
        English => format!(", {unsaved} not saved"),
    }
}
/// What brings it back, in the settings, the search and as a tooltip.
pub const SHOW_EDITOR: Text = Text::new("Editor zeigen", "Show editor");
/// Beside a file in trouble that nobody sees.
pub const SHOW_FILE: Text = Text::new("Zeigen", "Show");

/// A file in trouble while the editor is put away.
#[must_use]
pub fn not_arrived(name: &str, server: &str) -> String {
    match language() {
        German => format!("{name} ist nicht auf {server} angekommen"),
        English => format!("{name} did not arrive on {server}"),
    }
}

/// Buttons above the text, each with its keys.
pub const UNDO_TIP: Text = Text::new("Rückgängig (Strg+Z)", "Undo (Ctrl+Z)");
/// See [`UNDO_TIP`].
pub const REDO_TIP: Text = Text::new("Wiederholen (Strg+Y)", "Redo (Ctrl+Y)");
/// See [`UNDO_TIP`].
pub const FIND_TIP: Text = Text::new("Suchen und ersetzen (Strg+F)", "Find and replace (Ctrl+F)");
/// See [`UNDO_TIP`].
pub const WRAP_TIP: Text = Text::new("Zeilen umbrechen", "Wrap lines");
/// What the field of the search is for.
pub const FIND_HINT: Text = Text::new("Suchen", "Find");
/// What the second field of the search is for.
pub const REPLACE_HINT: Text = Text::new("Ersetzen durch", "Replace with");
/// Button of the search.
pub const PREVIOUS_HIT_TIP: Text = Text::new(
    "Vorheriger Treffer (Umschalt+Enter)",
    "Previous match (Shift+Enter)",
);
/// Button of the search.
pub const NEXT_HIT_TIP: Text = Text::new("Nächster Treffer (Enter)", "Next match (Enter)");
/// Button of the search.
pub const END_SEARCH_TIP: Text = Text::new("Suche schließen (Esc)", "Close search (Esc)");
/// Button that replaces the marked hit.
pub const REPLACE_HIT: Text = Text::new("Ersetzen", "Replace");
/// Button that replaces every hit.
pub const REPLACE_EVERY_HIT: Text = Text::new("Alle ersetzen", "Replace all");
/// Instead of the number of hits.
pub const NO_HITS: Text = Text::new("Nichts gefunden", "Nothing found");
/// Tooltip of the line and column below the text.
pub const GO_TO_TIP: Text = Text::new("Zu Zeile springen (Strg+G)", "Go to line (Ctrl+G)");
/// Button that jumps to the typed line.
pub const GO_TO: Text = Text::new("Gehe zu", "Go to");
/// Tooltip of the file type below the text.
pub const FILE_TYPE_TIP: Text = Text::new("Dateityp ändern", "Change file type");

/// Which hit is marked, counted from 1.
#[must_use]
pub fn hit_of(at: usize, hits: usize) -> String {
    match language() {
        German => format!("{at} von {hits}"),
        English => format!("{at} of {hits}"),
    }
}

/// What can be typed to go to a line.
#[must_use]
pub fn line_range(last: usize) -> String {
    match language() {
        German => format!("Zeile 1 bis {last}"),
        English => format!("Line 1 to {last}"),
    }
}

/// While the file is fetched.
#[must_use]
pub fn loading(name: &str) -> String {
    match language() {
        German => format!("{name} wird geladen …"),
        English => format!("Loading {name} …"),
    }
}

/// Heading when the file did not arrive.
#[must_use]
pub fn not_loaded_title(name: &str) -> String {
    match language() {
        German => format!("{name} konnte nicht geladen werden"),
        English => format!("{name} couldn't be loaded"),
    }
}

/// Heading for a file that a text editor would damage.
#[must_use]
pub fn not_text_title(name: &str) -> String {
    match language() {
        German => format!("{name} ist keine Textdatei"),
        English => format!("{name} is not a text file"),
    }
}

/// Heading for a file above the size limit.
#[must_use]
pub fn too_large_title(name: &str) -> String {
    match language() {
        German => format!("{name} ist zu groß für den Editor"),
        English => format!("{name} is too large for the editor"),
    }
}

/// The size of that file and the limit.
#[must_use]
pub fn too_large_body(size: &str) -> String {
    match language() {
        German => format!("Die Datei hat {size}. Sluice bearbeitet Dateien bis 10 MB."),
        English => format!("The file has {size}. Sluice edits files up to 10 MB."),
    }
}

/// Where the cursor is, counted from one.
#[must_use]
pub fn cursor_at(line: u32, column: u32) -> String {
    match language() {
        German => format!("Zeile {line}, Spalte {column}"),
        English => format!("Line {line}, column {column}"),
    }
}

/// Status after a save that arrived.
#[must_use]
pub fn sent_at(when: &str) -> String {
    match language() {
        German => format!("Hochgeladen, {when}"),
        English => format!("Uploaded, {when}"),
    }
}

/// Footer note after a file of this PC was saved.
#[must_use]
pub fn saved_at(when: &str) -> String {
    match language() {
        German => format!("Gespeichert, {when}"),
        English => format!("Saved, {when}"),
    }
}

/// Status after a save that did not arrive.
#[must_use]
pub fn not_sent(reason: &str) -> String {
    match language() {
        German => format!("Nicht hochgeladen: {reason}"),
        English => format!("Not uploaded: {reason}"),
    }
}

/// Heading of the question before unsaved text is closed.
#[must_use]
pub fn unsaved_text_title(name: &str) -> String {
    match language() {
        German => format!("Änderungen an {name} speichern?"),
        English => format!("Save the changes to {name}?"),
    }
}
/// What that question is about.
pub const UNSAVED_TEXT_BODY: Text = Text::new(
    "Die Änderungen sind noch nicht gespeichert.",
    "The changes are not saved yet.",
);

/// Heading of the question before several files with changes are closed.
#[must_use]
pub fn unsaved_files_title(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "Änderungen in einer Datei speichern?".to_owned(),
        (German, _) => format!("Änderungen in {count} Dateien speichern?"),
        (English, 1) => "Save the changes in one file?".to_owned(),
        (English, _) => format!("Save the changes in {count} files?"),
    }
}
/// What discarding means there.
pub const UNSAVED_FILES_BODY: Text = Text::new(
    "Was noch nicht gespeichert ist, ist beim Verwerfen weg.",
    "What is not saved yet is gone if you discard it.",
);
/// Button of that question.
pub const SAVE_ALL_AND_CLOSE: Text =
    Text::new("Alle speichern und schließen", "Save all and close");

/// Heading of the question about characters the file cannot hold.
pub const UNMAPPABLE_TITLE: Text = Text::new(
    "Zeichen fehlen in Windows-1252",
    "Characters are missing in Windows-1252",
);
/// What switching the encoding means.
pub const UTF8_MEANS: Text = Text::new(
    "Als UTF-8 bleiben alle Zeichen erhalten. Programme, die \
    Windows-1252 erwarten, zeigen Umlaute dann falsch an.",
    "As UTF-8 all characters are kept. Programs that expect Windows-1252 then show accented \
     letters wrongly.",
);
/// Button that switches the encoding and saves.
pub const USE_UTF8: Text = Text::new("Als UTF-8 speichern", "Save as UTF-8");
/// Button that leads back to the text.
pub const BACK: Text = Text::new("Zurück", "Back");

/// Characters the encoding of the file cannot hold.
#[must_use]
pub fn unmappable(characters: &[char]) -> String {
    let list: Vec<String> = characters.iter().take(5).map(char::to_string).collect();
    let lead = Text::new(
        "Diese Zeichen gibt es in Windows-1252 nicht",
        "Windows-1252 doesn't have these characters",
    );
    format!("{lead}: {}", list.join(" "))
}

//! Texts of the editor inside Sluice.

/// The button that closes the editor once the server has the text.
pub const SAVE_AND_CLOSE: &str = "Speichern und schließen";
/// Button that tries a download once more.
pub const EDITOR_RETRY: &str = "Erneut versuchen";
/// Button for a file the editor does not take.
pub const EDITOR_DOWNLOAD: &str = "Herunterladen";
/// Button for a file the editor does not take.
pub const EDITOR_OUTSIDE: &str = "Mit externem Programm öffnen";
/// What a file that is not text means for the editor.
pub const NOT_TEXT_BODY: &str = "Im Editor würde die Datei beschädigt. Du kannst sie \
    herunterladen oder mit einem anderen Programm öffnen.";
/// The same for a file of this PC, which is nothing to download.
pub const NOT_TEXT_HERE_BODY: &str = "Im Editor würde die Datei beschädigt. Du kannst sie mit \
    einem anderen Programm öffnen.";
/// Note above a text that is too long to be colored.
pub const NO_COLORS_NOTE: &str = "Große Datei, darum ohne Farben.";
/// Instead of the file type of a text that is too long to be colored.
pub const NO_COLORS: &str = "Text ohne Farben";
/// Status of a text that was changed.
pub const UNSAVED: &str = "Nicht gespeichert";
/// Status while a save is on its way.
pub const SENDING: &str = "Wird hochgeladen …";
/// Status while a file of this PC is written.
pub const SAVING: &str = "Wird gespeichert …";
/// Status of a save that was held back.
pub const NOT_SENT: &str = "Noch nicht hochgeladen";
/// Why a save did not reach the copy.
pub const COPY_NOT_WRITTEN: &str = "Die Datei auf diesem PC ließ sich nicht schreiben.";

/// The cross of a tab of the editor.
pub const CLOSE_FILE_TIP: &str = "Datei schließen (Strg+W)";
/// The cross of the editor itself.
pub const CLOSE_ALL_TIP: &str = "Alle Dateien schließen";
/// The button that puts the editor away.
pub const PUT_AWAY_TIP: &str = "Editor weglegen (Esc)";

/// What a tab says about its file: it has arrived.
pub const TAB_SAVED: &str = "gespeichert";
/// See [`TAB_SAVED`].
pub const TAB_UNSAVED: &str = "nicht gespeichert";
/// See [`TAB_SAVED`].
pub const TAB_SENDING: &str = "wird hochgeladen";
/// See [`TAB_SAVED`].
pub const TAB_LOADING: &str = "wird geladen";
/// See [`TAB_SAVED`].
pub const TAB_FAILED: &str = "nicht angekommen";
/// See [`TAB_SAVED`].
pub const TAB_NOT_SAVED: &str = "nicht gespeichert, Speichern ging nicht";
/// See [`TAB_SAVED`].
pub const TAB_CHANGED_OUTSIDE: &str = "außerhalb geändert";
/// See [`TAB_SAVED`].
pub const TAB_HELD: &str = "noch nicht hochgeladen";
/// See [`TAB_SAVED`].
pub const TAB_ASKS: &str = "wartet auf deine Antwort";

/// Status bar of the editor that is put away.
#[must_use]
pub fn files_in_editor(names: &[&str]) -> String {
    match names {
        [name] => format!("{name} im Editor"),
        _ => format!("{} Dateien im Editor", names.len()),
    }
}

/// Right after [`files_in_editor`], if any of them has changes.
#[must_use]
pub fn unsaved_in_editor(unsaved: usize) -> String {
    format!(", {unsaved} nicht gespeichert")
}
/// What brings it back, in the settings, the search and as a tooltip.
pub const SHOW_EDITOR: &str = "Editor zeigen";
/// Beside a file in trouble that nobody sees.
pub const SHOW_FILE: &str = "Zeigen";

/// A file in trouble while the editor is put away.
#[must_use]
pub fn not_arrived(name: &str, server: &str) -> String {
    format!("{name} ist nicht auf {server} angekommen")
}

/// Buttons above the text, each with its keys.
pub const UNDO_TIP: &str = "Rückgängig (Strg+Z)";
/// See [`UNDO_TIP`].
pub const REDO_TIP: &str = "Wiederholen (Strg+Y)";
/// See [`UNDO_TIP`].
pub const FIND_TIP: &str = "Suchen und ersetzen (Strg+F)";
/// See [`UNDO_TIP`].
pub const WRAP_TIP: &str = "Zeilen umbrechen";
/// What the field of the search is for.
pub const FIND_HINT: &str = "Suchen";
/// What the second field of the search is for.
pub const REPLACE_HINT: &str = "Ersetzen durch";
/// Button of the search.
pub const PREVIOUS_HIT_TIP: &str = "Vorheriger Treffer (Umschalt+Enter)";
/// Button of the search.
pub const NEXT_HIT_TIP: &str = "Nächster Treffer (Enter)";
/// Button of the search.
pub const END_SEARCH_TIP: &str = "Suche schließen (Esc)";
/// Button that replaces the marked hit.
pub const REPLACE_HIT: &str = "Ersetzen";
/// Button that replaces every hit.
pub const REPLACE_EVERY_HIT: &str = "Alle ersetzen";
/// Instead of the number of hits.
pub const NO_HITS: &str = "Nichts gefunden";
/// Tooltip of the line and column below the text.
pub const GO_TO_TIP: &str = "Zu Zeile springen (Strg+G)";
/// Button that jumps to the typed line.
pub const GO_TO: &str = "Gehe zu";
/// Tooltip of the file type below the text.
pub const FILE_TYPE_TIP: &str = "Dateityp ändern";

/// Which hit is marked, counted from 1.
#[must_use]
pub fn hit_of(at: usize, hits: usize) -> String {
    format!("{at} von {hits}")
}

/// What can be typed to go to a line.
#[must_use]
pub fn line_range(last: usize) -> String {
    format!("Zeile 1 bis {last}")
}

/// While the file is fetched.
#[must_use]
pub fn loading(name: &str) -> String {
    format!("{name} wird geladen …")
}

/// Heading when the file did not arrive.
#[must_use]
pub fn not_loaded_title(name: &str) -> String {
    format!("{name} konnte nicht geladen werden")
}

/// Heading for a file that a text editor would damage.
#[must_use]
pub fn not_text_title(name: &str) -> String {
    format!("{name} ist keine Textdatei")
}

/// Heading for a file above the size limit.
#[must_use]
pub fn too_large_title(name: &str) -> String {
    format!("{name} ist zu groß für den Editor")
}

/// The size of that file and the limit.
#[must_use]
pub fn too_large_body(size: &str) -> String {
    format!("Die Datei hat {size}. Sluice bearbeitet Dateien bis 10 MB.")
}

/// Where the cursor is, counted from one.
#[must_use]
pub fn cursor_at(line: u32, column: u32) -> String {
    format!("Zeile {line}, Spalte {column}")
}

/// Status after a save that arrived.
#[must_use]
pub fn sent_at(when: &str) -> String {
    format!("Hochgeladen, {when}")
}

/// Footer note after a file of this PC was saved.
#[must_use]
pub fn saved_at(when: &str) -> String {
    format!("Gespeichert, {when}")
}

/// Status after a save that did not arrive.
#[must_use]
pub fn not_sent(reason: &str) -> String {
    format!("Nicht hochgeladen: {reason}")
}

/// Heading of the question before unsaved text is closed.
#[must_use]
pub fn unsaved_text_title(name: &str) -> String {
    format!("Änderungen an {name} speichern?")
}
/// What that question is about.
pub const UNSAVED_TEXT_BODY: &str = "Die Änderungen sind noch nicht gespeichert.";

/// Heading of the question before several files with changes are closed.
#[must_use]
pub fn unsaved_files_title(count: usize) -> String {
    match count {
        1 => "Änderungen in einer Datei speichern?".to_owned(),
        _ => format!("Änderungen in {count} Dateien speichern?"),
    }
}
/// What discarding means there.
pub const UNSAVED_FILES_BODY: &str = "Was noch nicht gespeichert ist, ist beim Verwerfen weg.";
/// Button of that question.
pub const SAVE_ALL_AND_CLOSE: &str = "Alle speichern und schließen";

/// Heading of the question about characters the file cannot hold.
pub const UNMAPPABLE_TITLE: &str = "Zeichen fehlen in Windows-1252";
/// What switching the encoding means.
pub const UTF8_MEANS: &str = "Als UTF-8 bleiben alle Zeichen erhalten. Programme, die \
    Windows-1252 erwarten, zeigen Umlaute dann falsch an.";
/// Button that switches the encoding and saves.
pub const USE_UTF8: &str = "Als UTF-8 speichern";
/// Button that leads back to the text.
pub const BACK: &str = "Zurück";

/// Characters the encoding of the file cannot hold.
#[must_use]
pub fn unmappable(characters: &[char]) -> String {
    let list: Vec<String> = characters.iter().take(5).map(char::to_string).collect();
    format!(
        "Diese Zeichen gibt es in Windows-1252 nicht: {}",
        list.join(" ")
    )
}

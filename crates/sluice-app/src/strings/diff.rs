//! Texts of the differences between two versions of a file.

use sluice_core::{Encoding, LineEnding, Note};

/// Menu entry, link and button that open the differences.
pub const SHOW_DIFFERENCES: &str = "Unterschiede zeigen";
/// The version the editor holds, in the question about a conflict.
pub const YOUR_VERSION: &str = "Deine Fassung";
/// Heading while the versions are read.
pub const DIFF_LOADING: &str = "Die Fassungen werden geholt";
/// Heading when a version could not be read.
pub const DIFF_FAILED: &str = "Die Fassungen lassen sich nicht vergleichen";
/// Why a file on this PC is not shown.
pub const DIFF_UNREADABLE: &str = "Die Datei auf diesem PC ließ sich nicht lesen.";
/// Heading for two identical files.
pub const DIFF_SAME: &str = "Kein Unterschied";
/// Below it.
pub const DIFF_SAME_BODY: &str = "Beide Fassungen sind gleich.";
/// Heading for files beyond the limit.
pub const DIFF_TOO_LARGE: &str = "Zu groß für den Vergleich";
/// Below it.
pub const DIFF_TOO_LARGE_BODY: &str = "Sluice zeigt Unterschiede in Dateien bis 1 MB.";
/// Heading for pictures, archives and the like.
pub const DIFF_NOT_TEXT: &str = "Keine Textdatei";
/// Below it.
pub const DIFF_NOT_TEXT_BODY: &str =
    "Bei Bildern, Videos und Archiven lassen sich keine Zeilen vergleichen.";
/// Added below a note about how the files are stored.
pub const DIFF_SAME_TEXT: &str = "Der Text ist derselbe.";
/// Button in the title line.
pub const DIFF_PREVIOUS: &str = "Vorherige Änderung (Umschalt+F3)";
/// Button in the title line.
pub const DIFF_NEXT: &str = "Nächste Änderung (F3)";
/// One way to show the two versions.
pub const SIDE_BY_SIDE: &str = "Nebeneinander";
/// The other way.
pub const BELOW_EACH_OTHER: &str = "Untereinander";
/// Switch that shows unchanged lines, too.
pub const WHOLE_FILE: &str = "Ganze Datei";
/// What it does.
pub const WHOLE_FILE_HINT: &str = "Auch die unveränderten Zeilen zeigen";
/// Button that leads back to the comparison.
pub const BACK_TO_COMPARISON: &str = "Zurück zum Abgleich (Esc)";

/// The server as it is now, against what was typed.
#[must_use]
pub fn server_now(server: &str) -> String {
    format!("{server}, jetzt")
}

/// How the characters of a file are stored.
#[must_use]
pub fn encoding_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf8 => "UTF-8",
        Encoding::Utf8Bom => "UTF-8 mit BOM",
        Encoding::Utf16Le => "UTF-16 LE",
        Encoding::Utf16Be => "UTF-16 BE",
        Encoding::Windows1252 => "Windows-1252",
    }
}

/// How the lines of a file end.
#[must_use]
pub fn line_end_name(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "LF",
        LineEnding::Crlf => "CRLF",
        LineEnding::Mixed => "LF und CRLF",
    }
}

/// The heading where the text is the same and only the storing differs.
#[must_use]
pub fn only_stored(notes: &[Note]) -> &'static str {
    match notes {
        [Note::LineEnds(..)] => "Nur die Zeilenenden sind anders",
        [Note::Encoding(..)] => "Nur die Kodierung ist anders",
        [Note::LastBreak(_)] => "Nur der letzte Zeilenumbruch ist anders",
        _ => "Nur die Speicherung ist anders",
    }
}

/// One difference in the storing, with the names of both sides.
#[must_use]
pub fn note_text(note: Note, old: &str, new: &str) -> String {
    match note {
        Note::Encoding(before, after) => {
            let (before, after) = (encoding_name(before), encoding_name(after));
            format!("Kodierung: {old} {before}, {new} {after}.")
        }
        Note::LineEnds(before, after) => {
            let (before, after) = (line_end_name(before), line_end_name(after));
            format!("Zeilenenden: {old} {before}, {new} {after}.")
        }
        Note::LastBreak(on_old) => {
            let side = if on_old { old } else { new };
            format!("Nur die Fassung „{side}“ endet mit einem Zeilenumbruch.")
        }
    }
}

/// What differs besides the lines, for the end of the summary.
fn besides(note: Note) -> &'static str {
    match note {
        Note::Encoding(..) => "andere Kodierung",
        Note::LineEnds(..) => "andere Zeilenenden",
        Note::LastBreak(_) => "anderer letzter Zeilenumbruch",
    }
}

fn lines(count: usize) -> String {
    format!("{count} {}", if count == 1 { "Zeile" } else { "Zeilen" })
}

/// The line below the differences.
#[must_use]
pub fn diff_summary(changes: usize, added: usize, removed: usize, notes: &[Note]) -> String {
    let places = if changes == 1 {
        "Änderung"
    } else {
        "Änderungen"
    };
    let mut text = format!(
        "{changes} {places}: {} neu, {removed} entfernt",
        lines(added)
    );
    if !notes.is_empty() {
        let also: Vec<_> = notes.iter().copied().map(besides).collect();
        text = format!("{text}, außerdem {}", also.join(" und "));
    }
    text
}

/// Size and date of one side, behind its name.
#[must_use]
pub fn side_facts(size: &str, date: &str) -> String {
    if date.is_empty() {
        size.to_owned()
    } else {
        format!("{date}, {size}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_counts_and_says_what_else_differs() {
        let ends = Note::LineEnds(LineEnding::Crlf, LineEnding::Lf);

        assert_eq!(
            diff_summary(1, 1, 0, &[]),
            "1 Änderung: 1 Zeile neu, 0 entfernt"
        );
        assert_eq!(
            diff_summary(2, 5, 3, &[ends]),
            "2 Änderungen: 5 Zeilen neu, 3 entfernt, außerdem andere Zeilenenden"
        );
    }

    #[test]
    fn a_single_difference_in_the_storing_is_named_in_the_heading() {
        let ends = Note::LineEnds(LineEnding::Crlf, LineEnding::Lf);
        let last = Note::LastBreak(false);

        assert_eq!(only_stored(&[ends]), "Nur die Zeilenenden sind anders");
        assert_eq!(only_stored(&[ends, last]), "Nur die Speicherung ist anders");
        assert_eq!(
            note_text(last, "Webseite", "Dieser PC"),
            "Nur die Fassung „Dieser PC“ endet mit einem Zeilenumbruch."
        );
    }
}

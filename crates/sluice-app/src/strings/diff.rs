//! Texts of the differences between two versions of a file.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_core::{Encoding, LineEnding, Note};

/// Menu entry, link and button that open the differences.
pub const SHOW_DIFFERENCES: Text = Text::new("Unterschiede zeigen", "Show differences");
/// The version the editor holds, in the question about a conflict.
pub const YOUR_VERSION: Text = Text::new("Deine Fassung", "Your version");
/// Heading while the versions are read.
pub const DIFF_LOADING: Text = Text::new("Die Fassungen werden geholt", "Fetching the versions");
/// Heading when a version could not be read.
pub const DIFF_FAILED: Text = Text::new(
    "Die Fassungen lassen sich nicht vergleichen",
    "The versions can't be compared",
);
/// Why a file on this PC is not shown.
pub const DIFF_UNREADABLE: Text = Text::new(
    "Die Datei auf diesem PC ließ sich nicht lesen.",
    "The file on this PC couldn't be read.",
);
/// Heading for two identical files.
pub const DIFF_SAME: Text = Text::new("Kein Unterschied", "No difference");
/// Below it.
pub const DIFF_SAME_BODY: Text = Text::new(
    "Beide Fassungen sind gleich.",
    "Both versions are the same.",
);
/// Heading for files beyond the limit.
pub const DIFF_TOO_LARGE: Text = Text::new("Zu groß für den Vergleich", "Too large to compare");
/// Below it.
pub const DIFF_TOO_LARGE_BODY: Text = Text::new(
    "Sluice zeigt Unterschiede in Dateien bis 1 MB.",
    "Sluice shows differences in files up to 1 MB.",
);
/// Heading for pictures, archives and the like.
pub const DIFF_NOT_TEXT: Text = Text::new("Keine Textdatei", "Not a text file");
/// Below it.
pub const DIFF_NOT_TEXT_BODY: Text = Text::new(
    "Bei Bildern, Videos und Archiven lassen sich keine Zeilen vergleichen.",
    "In pictures, videos and archives there are no lines to compare.",
);
/// Added below a note about how the files are stored.
pub const DIFF_SAME_TEXT: Text = Text::new("Der Text ist derselbe.", "The text is the same.");
/// Button in the title line.
pub const DIFF_PREVIOUS: Text = Text::new(
    "Vorherige Änderung (Umschalt+F3)",
    "Previous change (Shift+F3)",
);
/// Button in the title line.
pub const DIFF_NEXT: Text = Text::new("Nächste Änderung (F3)", "Next change (F3)");
/// One way to show the two versions.
pub const SIDE_BY_SIDE: Text = Text::new("Nebeneinander", "Side by side");
/// The other way.
pub const BELOW_EACH_OTHER: Text = Text::new("Untereinander", "One below the other");
/// Switch that shows unchanged lines, too.
pub const WHOLE_FILE: Text = Text::new("Ganze Datei", "Whole file");
/// What it does.
pub const WHOLE_FILE_HINT: Text = Text::new(
    "Auch die unveränderten Zeilen zeigen",
    "Show the unchanged lines too",
);
/// Button that leads back to the comparison.
pub const BACK_TO_COMPARISON: Text =
    Text::new("Zurück zum Abgleich (Esc)", "Back to the comparison (Esc)");

/// The server as it is now, against what was typed.
#[must_use]
pub fn server_now(server: &str) -> String {
    match language() {
        German => format!("{server}, jetzt"),
        English => format!("{server}, now"),
    }
}

/// How the characters of a file are stored.
#[must_use]
pub fn encoding_name(encoding: Encoding) -> Text {
    match encoding {
        Encoding::Utf8 => Text::new("UTF-8", "UTF-8"),
        Encoding::Utf8Bom => Text::new("UTF-8 mit BOM", "UTF-8 with BOM"),
        Encoding::Utf16Le => Text::new("UTF-16 LE", "UTF-16 LE"),
        Encoding::Utf16Be => Text::new("UTF-16 BE", "UTF-16 BE"),
        Encoding::Windows1252 => Text::new("Windows-1252", "Windows-1252"),
    }
}

/// How the lines of a file end.
#[must_use]
pub fn line_end_name(ending: LineEnding) -> Text {
    match ending {
        LineEnding::Lf => Text::new("LF", "LF"),
        LineEnding::Crlf => Text::new("CRLF", "CRLF"),
        LineEnding::Mixed => Text::new("LF und CRLF", "LF and CRLF"),
    }
}

/// The heading where the text is the same and only the storing differs.
#[must_use]
pub fn only_stored(notes: &[Note]) -> Text {
    match notes {
        [Note::LineEnds(..)] => Text::new(
            "Nur die Zeilenenden sind anders",
            "Only the line endings differ",
        ),
        [Note::Encoding(..)] => {
            Text::new("Nur die Kodierung ist anders", "Only the encoding differs")
        }
        [Note::LastBreak(_)] => Text::new(
            "Nur der letzte Zeilenumbruch ist anders",
            "Only the last line break differs",
        ),
        _ => Text::new(
            "Nur die Speicherung ist anders",
            "Only the way it is stored differs",
        ),
    }
}

/// One difference in the storing, with the names of both sides.
#[must_use]
pub fn note_text(note: Note, old: &str, new: &str) -> String {
    match note {
        Note::Encoding(before, after) => {
            let (before, after) = (encoding_name(before), encoding_name(after));
            let lead = Text::new("Kodierung", "Encoding");
            format!("{lead}: {old} {before}, {new} {after}.")
        }
        Note::LineEnds(before, after) => {
            let (before, after) = (line_end_name(before), line_end_name(after));
            let lead = Text::new("Zeilenenden", "Line endings");
            format!("{lead}: {old} {before}, {new} {after}.")
        }
        Note::LastBreak(on_old) => {
            let side = if on_old { old } else { new };
            match language() {
                German => format!("Nur die Fassung „{side}“ endet mit einem Zeilenumbruch."),
                English => format!("Only the version “{side}” ends with a line break."),
            }
        }
    }
}

/// What differs besides the lines, for the end of the summary.
fn besides(note: Note) -> Text {
    match note {
        Note::Encoding(..) => Text::new("andere Kodierung", "another encoding"),
        Note::LineEnds(..) => Text::new("andere Zeilenenden", "other line endings"),
        Note::LastBreak(_) => Text::new("anderer letzter Zeilenumbruch", "another last line break"),
    }
}

fn lines(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Zeile".to_owned(),
        (German, _) => format!("{count} Zeilen"),
        (English, 1) => "1 line".to_owned(),
        (English, _) => format!("{count} lines"),
    }
}

/// The line below the differences.
#[must_use]
pub fn diff_summary(changes: usize, added: usize, removed: usize, notes: &[Note]) -> String {
    let added = lines(added);
    let mut text = match (language(), changes) {
        (German, 1) => format!("1 Änderung: {added} neu, {removed} entfernt"),
        (German, _) => format!("{changes} Änderungen: {added} neu, {removed} entfernt"),
        (English, 1) => format!("1 change: {added} added, {removed} removed"),
        (English, _) => format!("{changes} changes: {added} added, {removed} removed"),
    };
    if !notes.is_empty() {
        let also: Vec<_> = notes.iter().map(|&note| besides(note).get()).collect();
        let (besides, and) = (Text::new("außerdem", "also"), Text::new("und", "and"));
        text = format!("{text}, {besides} {}", also.join(&format!(" {and} ")));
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

        assert_eq!(
            only_stored(&[ends]).get(),
            "Nur die Zeilenenden sind anders"
        );
        assert_eq!(
            only_stored(&[ends, last]).get(),
            "Nur die Speicherung ist anders"
        );
        assert_eq!(
            note_text(last, "Webseite", "Dieser PC"),
            "Nur die Fassung „Dieser PC“ endet mit einem Zeilenumbruch."
        );
    }
}

//! A text with a number reads right for none, one and two.

use sluice_core::UiLanguage::{self, English, German};

use super::*;

/// Every noun that stands behind a number, as one and as several.
const NOUNS: [(&str, &str); 11] = [
    ("file", "files"),
    ("folder", "folders"),
    ("item", "items"),
    ("line", "lines"),
    ("change", "changes"),
    ("transfer", "transfers"),
    ("match", "matches"),
    ("entry", "entries"),
    ("Datei", "Dateien"),
    ("Eintrag", "Einträge"),
    ("Zeile", "Zeilen"),
];

/// The texts that are said for any number. The bar of the open files speaks only of several.
fn said(count: usize) -> Vec<String> {
    vec![
        changes(count, true),
        changes(count, false),
        selected(count),
        folder_summary(count, None, 0, None),
        compare_seen(count, count),
        and_more(count),
        diff_summary(count, count, 0, &[]),
        unsaved_in_editor(count),
        unsaved_files_title(count),
        paths_copied(count),
        import_count(count),
        skipped(count),
        log_paused(count),
        rights_so_far(count),
        hits_in(count, Some(count)),
        refused_folders(count),
        more_lines(count),
        awaiting_login(count),
        close_while_transferring(count),
        not_run_missing(count),
        leave_while_running(count),
    ]
}

fn check(language: UiLanguage) {
    speak(language);
    for count in 0..3 {
        for text in said(count) {
            let words: Vec<&str> = text.split([' ', ',', '.', ':']).collect();
            for pair in words.windows(2) {
                let Ok(number) = pair[0].trim_start_matches('(').parse::<usize>() else {
                    continue;
                };
                let wrong = NOUNS.iter().any(|(one, many)| {
                    let other = if number == 1 { many } else { one };
                    pair[1] == *other && one != many
                });
                assert!(!wrong, "{text}");
            }
        }
    }
}

#[test]
fn numbers_agree_with_their_words_in_english() {
    check(English);
    assert_eq!(advanced(2), "Advanced (2 in use)");
    assert_eq!(advanced(0), "Advanced");
    assert_eq!(import_count(1), "Import 1 server");
}

#[test]
fn numbers_agree_with_their_words_in_german() {
    check(German);
    assert_eq!(advanced(2), "Erweitert (2 aktiv)");
}

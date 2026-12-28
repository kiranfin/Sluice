//! Rules every text follows. They are checked over the sources of the texts, so that a new
//! one is covered without being listed anywhere.

use std::{fs, path::Path};

/// Words that give away German in a text that is to be English.
const GERMAN_WORDS: [&str; 16] = [
    "der", "das", "und", "nicht", "ist", "ein", "eine", "mit", "wird", "oder", "kein", "datei",
    "dateien", "ordner", "löschen", "auf",
];

/// Places of the app a text can send the user to.
const PLACES: [(&str, &str); 4] = [
    ("Erweitert", "Advanced"),
    ("Verbinden über", "Connect through"),
    ("Einstellungen", "Settings"),
    ("Live-Server", "live server"),
];

/// The sources of all texts, without their tests.
fn sources() -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("strings.rs")];
    let folder = fs::read_dir(src.join("strings")).expect("the folder of the texts");
    files.extend(folder.map(|entry| entry.expect("a file of texts").path()));
    files
        .iter()
        .filter(|path| !path.ends_with("rules.rs"))
        .map(|path| {
            let source = fs::read_to_string(path).expect("a readable file of texts");
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            let lines = code
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"));
            lines.collect::<Vec<_>>().join("\n")
        })
        .collect()
}

/// The string literal that `code` starts with, and what follows it.
fn literal(code: &str) -> (String, &str) {
    let mut text = String::new();
    let mut letters = code.char_indices().skip(1).peekable();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '"' => return (text, &code[at + 1..]),
            '\\' => match letters.next() {
                // A literal that goes on in the next line.
                Some((_, '\n' | '\r')) => {
                    while letters.next_if(|(_, next)| next.is_whitespace()).is_some() {}
                }
                Some((_, escaped)) => text.push(escaped),
                None => {}
            },
            other => text.push(other),
        }
    }
    (text, "")
}

/// The German and the English of every `Text::new` in `code`.
fn pairs(code: &str) -> Vec<(String, String)> {
    let made = code.split("Text::new(").skip(1);
    made.filter_map(|rest| {
        let rest = rest.trim_start();
        if !rest.starts_with('"') {
            return None;
        }
        let (german, rest) = literal(rest);
        let rest = rest.trim_start_matches([',', ' ', '\n', '\r']);
        Some((german, literal(rest).0))
    })
    .collect()
}

/// The literals of the match arm that `code` starts with, up to the arm that follows.
fn arm(mut code: &str) -> Vec<String> {
    let (mut found, mut depth) = (Vec::new(), 0_i32);
    while let Some(letter) = code.chars().next() {
        if letter == '"' {
            let (text, rest) = literal(code);
            found.push(text);
            code = rest;
            continue;
        }
        match letter {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth < 0 || (depth == 0 && (letter == ',' || letter == '}')) {
            break;
        }
        code = &code[letter.len_utf8()..];
    }
    found
}

/// Every text that is only spoken in English.
fn english() -> Vec<String> {
    let mut found = Vec::new();
    for code in sources() {
        found.extend(pairs(&code).into_iter().map(|(_, english)| english));
        for (at, _) in code.match_indices("English") {
            let line = code[at..].split('\n').next().unwrap_or_default();
            if let Some(arrow) = line.find("=>") {
                found.extend(arm(code[at + arrow + 2..].trim_start()));
            }
        }
    }
    found
}

#[test]
fn english_texts_are_english() {
    let english = english();
    assert!(english.len() > 500, "only {} texts found", english.len());
    for text in english {
        // Names inside a text are filled in, so what stands in braces is not a word of it.
        let words = text.split('{').map(|part| match part.split_once('}') {
            Some((_, after)) => after,
            None => part,
        });
        let words = words.collect::<Vec<_>>().join(" ").to_lowercase();
        assert!(!words.contains(['ä', 'ö', 'ü', 'ß']), "{text}");
        let mut words = words.split(|letter: char| !letter.is_alphabetic());
        assert!(!words.any(|word| GERMAN_WORDS.contains(&word)), "{text}");
    }
}

#[test]
fn no_text_is_empty() {
    for (german, english) in sources().iter().flat_map(|code| pairs(code)) {
        assert!(
            !german.is_empty() && !english.is_empty(),
            "{german} {english}"
        );
    }
}

#[test]
fn a_place_is_named_as_it_is_called_there() {
    for (german, english) in sources().iter().flat_map(|code| pairs(code)) {
        for (here, there) in PLACES {
            let english = english.to_lowercase();
            assert!(
                !german.contains(here) || english.contains(&there.to_lowercase()),
                "{german} names {here}, but {english} not {there}"
            );
        }
    }
}

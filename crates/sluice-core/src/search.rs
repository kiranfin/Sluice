//! How what is typed finds files, servers and commands: ranked in the search, and in the
//! order of the list in the filter above it.

use std::ops::Range;

/// How well a text fits a query. The smaller, the better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// The text begins with what was typed.
    Start,
    /// Every typed word begins a word of the text.
    Words,
    /// The typed words are somewhere in it.
    Inside,
}

/// What separates the words of file and server names.
fn separates(character: char) -> bool {
    !character.is_alphanumeric()
}

/// Whether `word` stands at the start of a word of `text`.
fn begins_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word)
        .any(|(at, _)| text[..at].chars().next_back().is_none_or(separates))
}

/// How `text` fits `query`, both in small letters, or `None` if a typed word is missing.
fn fit(query: &str, words: &[&str], text: &str) -> Option<Fit> {
    if !words.iter().all(|word| text.contains(word)) {
        return None;
    }
    Some(if text.starts_with(query) {
        Fit::Start
    } else if words.iter().all(|word| begins_a_word(text, word)) {
        Fit::Words
    } else {
        Fit::Inside
    })
}

/// The positions of the `texts` that fit `query`, the best first and at most `limit`. Every
/// typed word has to be in the text, in any order and regardless of capitals. Texts that fit
/// equally well keep their order; without a query they all do.
#[must_use]
pub fn search<'a>(
    query: &str,
    texts: impl IntoIterator<Item = &'a str>,
    limit: usize,
) -> Vec<usize> {
    search_either(query, texts.into_iter().map(|text| [text, ""]), limit)
}

/// As [`search`], for what goes by two names, such as a command of the app in both of its
/// languages. All typed words have to be in one of the two, and the better fit counts.
#[must_use]
pub fn search_either<'a>(
    query: &str,
    names: impl IntoIterator<Item = [&'a str; 2]>,
    limit: usize,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let better = |names: [&str; 2]| {
        let fits = names.map(|name| fit(&query, &words, &name.to_lowercase()));
        fits.into_iter().flatten().min()
    };
    let mut found: Vec<(Fit, usize)> = names
        .into_iter()
        .enumerate()
        .filter_map(|(at, names)| Some((better(names)?, at)))
        .collect();
    found.sort_by_key(|&(fit, _)| fit);
    found.into_iter().take(limit).map(|(_, at)| at).collect()
}

/// Whether the filter above a list keeps `name`: every typed word is in it, in any order and
/// regardless of capitals. Without a word it keeps everything.
#[must_use]
pub fn keeps(filter: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let filter = filter.to_lowercase();
    filter.split_whitespace().all(|word| name.contains(word))
}

/// Where the typed words stand in `name`, to mark them there. The ranges are in bytes of
/// `name`, in order and without overlaps.
#[must_use]
pub fn marked(filter: &str, name: &str) -> Vec<Range<usize>> {
    // Small letters may take more or fewer bytes, so each byte remembers where it came from.
    let (mut small, mut origin) = (String::new(), Vec::new());
    for (start, character) in name.char_indices() {
        small.extend(character.to_lowercase());
        origin.resize(small.len(), start..start + character.len_utf8());
    }
    let filter = filter.to_lowercase();
    let mut found: Vec<Range<usize>> = filter
        .split_whitespace()
        .filter_map(|word| {
            let at = small.find(word)?;
            Some(origin[at].start..origin[at + word.len() - 1].end)
        })
        .collect();
    found.sort_by_key(|range| range.start);
    found.dedup_by(|next, kept| {
        let overlaps = next.start < kept.end;
        if overlaps {
            kept.end = kept.end.max(next.end);
        }
        overlaps
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXTS: [&str; 5] = [
        "old-index.html",
        "reindex.sh",
        "index.html",
        "Über Sluice",
        "Server verwalten …",
    ];

    fn found(query: &str) -> Vec<&'static str> {
        let positions = search(query, TEXTS, TEXTS.len());
        positions.into_iter().map(|at| TEXTS[at]).collect()
    }

    #[test]
    fn either_of_two_names_finds_it_and_the_better_fit_counts() {
        let names = [["Delete folder", "Ordner löschen"], ["Löschen", "Delete"]];
        assert_eq!(search_either("lösch", names, 9), [1, 0]);
        assert_eq!(search_either("ordner", names, 9), [0]);
        // Words of both names together are not one name.
        assert_eq!(search_either("ordner delete", names, 9), [0usize; 0]);
    }

    #[test]
    fn a_start_comes_before_a_word_and_that_before_the_middle() {
        assert_eq!(
            found("index"),
            ["index.html", "old-index.html", "reindex.sh"]
        );
    }

    #[test]
    fn every_word_has_to_be_there_in_any_order() {
        assert_eq!(found("html old"), ["old-index.html"]);
        assert_eq!(found("html old missing"), Vec::<&str>::new());
    }

    #[test]
    fn capitals_do_not_matter_and_that_holds_for_umlauts() {
        assert_eq!(found("  über "), ["Über Sluice"]);
        assert_eq!(found("SERVER"), ["Server verwalten …"]);
    }

    #[test]
    fn the_filter_wants_every_word_and_takes_an_empty_one() {
        assert!(keeps("", "index.html"));
        assert!(keeps("HTML ind", "index.html"));
        assert!(keeps("über", "Über.txt"));
        assert!(!keeps("html old", "index.html"));
    }

    #[test]
    fn the_filter_marks_what_was_typed_without_overlaps() {
        let ranges = |filter, name| {
            let found = marked(filter, name).into_iter();
            found
                .map(|range| (range.start, range.end))
                .collect::<Vec<_>>()
        };
        assert_eq!(ranges("html in", "index.html"), [(0, 2), (6, 10)]);
        assert_eq!(ranges("inde dex", "index.html"), [(0, 5)]);
        assert_eq!(ranges("üb", "Über.txt"), [(0, 3)]);
        // The small form of this letter is two characters long.
        assert_eq!(ranges("x", "İx"), [(2, 3)]);
        assert_eq!(ranges("", "index.html"), []);
    }

    #[test]
    fn without_a_query_the_order_stays_and_the_limit_holds() {
        assert_eq!(found(""), TEXTS);
        assert_eq!(search("", TEXTS, 2), [0, 1]);
    }
}

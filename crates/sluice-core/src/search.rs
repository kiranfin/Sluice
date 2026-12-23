//! How what is typed into the search finds files, servers and commands.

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
    let query = query.trim().to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut found: Vec<(Fit, usize)> = texts
        .into_iter()
        .enumerate()
        .filter_map(|(at, text)| Some((fit(&query, &words, &text.to_lowercase())?, at)))
        .collect();
    found.sort_by_key(|&(fit, _)| fit);
    found.into_iter().take(limit).map(|(_, at)| at).collect()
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
    fn without_a_query_the_order_stays_and_the_limit_holds() {
        assert_eq!(found(""), TEXTS);
        assert_eq!(search("", TEXTS, 2), [0, 1]);
    }
}

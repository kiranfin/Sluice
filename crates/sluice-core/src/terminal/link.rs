//! Web addresses in the output of the shell. Only what is written out is a link, so that
//! what the user sees is what opens.

use std::ops::Range;

/// The only kinds that are opened.
const SCHEMES: [&str; 2] = ["http://", "https://"];

/// Never part of an address.
fn ends_link(c: char) -> bool {
    c.is_whitespace() || c.is_control() || "<>\"'`|".contains(c)
}

/// Punctuation after an address belongs to the sentence around it. A closing bracket
/// stays if the address opens one itself.
fn trimmed(link: &[char]) -> usize {
    let mut length = link.len();
    while let Some(&last) = link[..length].last() {
        let opened = match last {
            ')' => Some('('),
            ']' => Some('['),
            '}' => Some('{'),
            '.' | ',' | ';' | ':' | '!' | '?' => None,
            _ => break,
        };
        let count = |wanted| link[..length].iter().filter(|&&c| c == wanted).count();
        if opened.is_some_and(|opened| count(opened) >= count(last)) {
            break;
        }
        length -= 1;
    }
    length
}

/// The web address that covers the character at `column`, and where it stands in `line`,
/// counted in characters.
#[must_use]
pub fn link_at(line: &str, column: usize) -> Option<(Range<usize>, String)> {
    let chars: Vec<char> = line.chars().collect();
    let mut start = 0;
    while start <= column.min(chars.len().saturating_sub(1)) {
        let rest: String = chars[start..].iter().take("https://".len()).collect();
        let Some(scheme) = SCHEMES.iter().find(|scheme| rest.starts_with(*scheme)) else {
            start += 1;
            continue;
        };
        let end = chars[start..]
            .iter()
            .position(|&c| ends_link(c))
            .map_or(chars.len(), |length| start + length);
        let end = start + trimmed(&chars[start..end]);
        if (start..end).contains(&column) && end - start > scheme.len() {
            return Some((start..end, chars[start..end].iter().collect()));
        }
        start = end.max(start + 1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(line: &str, column: usize) -> Option<String> {
        link_at(line, column).map(|(_, link)| link)
    }

    #[test]
    fn finds_the_address_under_the_pointer() {
        let line = "see https://example.com/a?b=1 and http://b.test";
        assert_eq!(found(line, 4).as_deref(), Some("https://example.com/a?b=1"));
        assert_eq!(found(line, 40).as_deref(), Some("http://b.test"));
        assert_eq!(found(line, 0), None);
        assert_eq!(found(line, 31), None);
    }

    #[test]
    fn leaves_out_the_punctuation_around_it() {
        let line = "(https://en.wikipedia.org/wiki/Rust_(language)).";
        assert_eq!(
            found(line, 10).as_deref(),
            Some("https://en.wikipedia.org/wiki/Rust_(language)")
        );
    }

    #[test]
    fn counts_in_characters() {
        let line = "Übersicht: https://example.com";
        assert_eq!(link_at(line, 11).map(|(range, _)| range), Some(11..30));
    }

    #[test]
    fn opens_nothing_but_web_addresses() {
        assert_eq!(found("file:///c:/windows/system32/calc.exe", 3), None);
        assert_eq!(found("javascript:alert(1)", 3), None);
        assert_eq!(found("https://", 3), None);
        assert_eq!(found("", 0), None);
    }
}

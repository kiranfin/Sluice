//! Release notes as `CHANGELOG.md` writes them: a heading for each version, paragraphs,
//! hyphen lists, inline code and links. Notes also come from the net, so nothing else is
//! understood and nothing is ever loaded for them.

use std::ops::Range;

/// A paragraph or a point of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteBlock {
    /// Whether it is a point of a list.
    pub point: bool,
    /// Its words, without the marks around them.
    pub text: String,
    /// The places in `text` that are code.
    pub code: Vec<Range<usize>>,
}

/// What changed in one version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionNotes {
    /// The number as the heading writes it.
    pub version: String,
    /// What the section says.
    pub notes: Vec<NoteBlock>,
}

/// The versions of a changelog in the order it lists them, the newest first.
#[must_use]
pub fn versions_noted(changelog: &str) -> Vec<VersionNotes> {
    // What stands before the first heading is the title.
    let sections = changelog.split("\n## ").skip(1);
    sections
        .filter_map(|section| {
            let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
            let version = heading.split_whitespace().next()?.to_owned();
            Some(VersionNotes {
                version,
                notes: release_notes(body),
            })
        })
        .collect()
}

/// The blocks of release notes, such as one section of the changelog. A line that follows
/// another one goes on with it.
#[must_use]
pub fn release_notes(text: &str) -> Vec<NoteBlock> {
    let mut blocks: Vec<(bool, String)> = Vec::new();
    let mut open = false;
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            open = false;
        } else if let Some(point) = line.strip_prefix("- ") {
            blocks.push((true, point.to_owned()));
            open = true;
        } else if let Some((_, words)) = blocks.last_mut().filter(|_| open) {
            words.push(' ');
            words.push_str(line);
        } else {
            blocks.push((false, line.to_owned()));
            open = true;
        }
    }
    blocks
        .into_iter()
        .map(|(point, words)| {
            let (text, code) = inline(&words);
            NoteBlock { point, text, code }
        })
        .collect()
}

/// Takes the marks of code and links out of `words` and says where code stood.
fn inline(words: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::with_capacity(words.len());
    let mut code = Vec::new();
    let mut rest = words;
    while let Some(at) = rest.find(['`', '[']) {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((inside, after)) = code_span(rest) {
            let from = text.len();
            text.push_str(inside);
            code.push(from..text.len());
            rest = after;
        } else if let Some((label, after)) = link(rest) {
            text.push_str(label);
            rest = after;
        } else {
            // A lone mark is just a letter. Both marks are one byte long.
            text.push_str(&rest[..1]);
            rest = &rest[1..];
        }
    }
    text.push_str(rest);
    (text, code)
}

fn code_span(from: &str) -> Option<(&str, &str)> {
    from.strip_prefix('`')?.split_once('`')
}

/// The words of `[words](address)`. The address is dropped, nothing in notes is followed.
fn link(from: &str) -> Option<(&str, &str)> {
    let (label, rest) = from.strip_prefix('[')?.split_once("](")?;
    let (_, after) = rest.split_once(')')?;
    (!label.contains(']')).then_some((label, after))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(point: bool, text: &str) -> NoteBlock {
        NoteBlock {
            point,
            text: text.to_owned(),
            code: Vec::new(),
        }
    }

    #[test]
    fn versions_paragraphs_and_points_are_told_apart() {
        let text = "# Changelog\n\n## 1.1.0\n\nAbout updates,\nand more.\n\n- One\n  goes on.\n- Two\n\n## 1.0.0\n\n- Old\n";

        let found = versions_noted(text);

        assert_eq!(found.len(), 2);
        assert_eq!(found[0].version, "1.1.0");
        assert_eq!(
            found[0].notes,
            [
                block(false, "About updates, and more."),
                block(true, "One goes on."),
                block(true, "Two"),
            ]
        );
        assert_eq!(found[1].notes, [block(true, "Old")]);
    }

    #[test]
    fn windows_line_ends_and_a_note_behind_the_number_do_not_matter() {
        let found = versions_noted("# Changelog\r\n\r\n## 0.3.0 (in development)\r\n\r\n- A\r\n");

        assert_eq!(found[0].version, "0.3.0");
        assert_eq!(found[0].notes, [block(true, "A")]);
    }

    #[test]
    fn code_is_marked_and_links_are_only_their_words() {
        let notes = release_notes("Über `.env*` see the [log](https://a.test/x).");

        assert_eq!(notes[0].text, "Über .env* see the log.");
        assert_eq!(&notes[0].text[notes[0].code[0].clone()], ".env*");
    }

    #[test]
    fn a_lone_mark_stays_as_it_is() {
        for text in ["a ` b", "[x] and [y](no end", "a [b] (c)", "`"] {
            assert_eq!(release_notes(text)[0].text, text);
        }
    }

    #[test]
    fn the_changelog_has_a_section_for_this_version() {
        let found = versions_noted(include_str!("../../../CHANGELOG.md"));

        let mine = found
            .iter()
            .find(|release| release.version == env!("CARGO_PKG_VERSION"));
        assert!(mine.is_some_and(|release| !release.notes.is_empty()));
        assert_eq!(found.last().map(|r| r.version.as_str()), Some("0.1.0"));
    }
}

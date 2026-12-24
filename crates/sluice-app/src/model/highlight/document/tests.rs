use std::ops::Range;

use super::*;

const UNLIMITED: Budget = Budget {
    time: Duration::MAX,
    longest: LONGEST_COLORED,
};
/// One line per run.
const ONE_LINE: Budget = Budget {
    time: Duration::ZERO,
    longest: LONGEST_COLORED,
};

/// A text and its colors, edited the way the editor reports it.
struct Edited {
    text: Rope,
    document: Document,
}

impl Edited {
    fn new(language: &str, text: &str) -> Self {
        let syntax = SYNTAXES.find_syntax_by_token(language).unwrap();
        let mut edited = Self {
            text: Rope::from(text),
            document: Document::new(syntax),
        };
        edited.document.fit(edited.text.lines_len());
        edited
    }

    fn replace(&mut self, range: Range<usize>, with: &str) {
        let new_end = range.start + with.len();
        let start_position = self.text.offset_to_point(range.start);
        let old_end_position = self.text.offset_to_point(range.end);
        self.text.replace(range.clone(), with);
        self.document.edit(&InputEdit {
            start_byte: range.start,
            old_end_byte: range.end,
            new_end_byte: new_end,
            start_position,
            old_end_position,
            new_end_position: self.text.offset_to_point(new_end),
        });
        self.document.fit(self.text.lines_len());
    }

    fn colors(&self) -> Vec<Vec<Span>> {
        (0..self.text.lines_len())
            .map(|row| self.document.spans(row).to_vec())
            .collect()
    }

    /// The colors the text gets when it is parsed as a whole.
    fn full(&self, language: &str) -> Vec<Vec<Span>> {
        let mut fresh = Self::new(language, &self.text.to_string());
        fresh.document.parse(&fresh.text, UNLIMITED);
        fresh.colors()
    }
}

/// The same numbers on every run, so that a failure can be followed.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 33).unwrap() % limit
    }
}

#[test]
fn after_random_edits_the_colors_are_those_of_a_full_parse() {
    const PIECES: [&str; 16] = [
        "/*",
        "*/",
        "\"",
        "'",
        "\n",
        "x",
        " ",
        "{",
        "}",
        "<!--",
        "-->",
        "<script>",
        "</script>",
        "#",
        "é\n\n",
        "<?php ",
    ];
    let samples = [
        ("rs", "fn main() {\n    let a = \"b\"; // c\n}\n"),
        (
            "html",
            "<p class=\"a\">\n<style>\np { color: red; }\n</style>\n</p>\n",
        ),
        ("yaml", "a:\n  b: |\n    c\n  d: \"e\"\n"),
        ("sh", "cat <<END\n$a\nEND\nif true; then echo 'x'; fi\n"),
    ];
    for (language, sample) in samples {
        let mut edited = Edited::new(language, &sample.repeat(4));
        let mut random = Random(7);
        for step in 0..300 {
            let text = edited.text.to_string();
            let boundaries: Vec<usize> = (0..=text.len())
                .filter(|at| text.is_char_boundary(*at))
                .collect();
            let start = random.below(boundaries.len());
            let end = (start + random.below(4) * random.below(8)).min(boundaries.len() - 1);
            let with = if random.below(4) == 0 {
                ""
            } else {
                PIECES[random.below(PIECES.len())]
            };
            edited.replace(boundaries[start]..boundaries[end], with);
            // Sometimes the next key comes before the parser is through.
            for _ in 0..random.below(5) {
                edited.document.parse(&edited.text, ONE_LINE);
            }
            if step % 20 == 19 {
                edited.document.parse(&edited.text, UNLIMITED);
                assert_eq!(edited.colors(), edited.full(language), "{language} {step}");
            }
        }
    }
}

#[test]
fn an_edit_that_leaves_the_state_alone_costs_one_line() {
    let mut edited = Edited::new("rs", &"let a = 1;\n".repeat(100));
    edited.document.parse(&edited.text, UNLIMITED);
    edited.replace(4..5, "b");
    edited.document.parse(&edited.text, ONE_LINE);
    assert!(!edited.document.pending());
}

#[test]
fn an_opened_comment_recolors_everything_below_it() {
    let mut edited = Edited::new("rs", &"let a = 1;\n".repeat(100));
    edited.document.parse(&edited.text, UNLIMITED);
    edited.replace(0..0, "/*");
    edited.document.parse(&edited.text, ONE_LINE);
    assert!(edited.document.pending());
    edited.document.parse(&edited.text, UNLIMITED);
    assert_eq!(edited.document.spans(99)[0].color, "comment");
}

#[test]
fn a_long_line_waits_for_a_run_that_may_take_it() {
    let text = format!("let a = 1;\nlet b = \"{}\";\nlet c = 3;\n", "x".repeat(100));
    let mut edited = Edited::new("rs", &text);
    let short = Budget {
        longest: 50,
        ..UNLIMITED
    };
    edited.document.parse(&edited.text, short);
    assert_ne!(edited.document.spans(0), []);
    assert!(edited.document.spans(1).is_empty() && edited.document.spans(2).is_empty());
    edited.document.parse(&edited.text, UNLIMITED);
    assert!(!edited.document.pending() && !edited.document.spans(2).is_empty());
}

#[test]
fn a_line_too_long_for_colors_stays_plain_and_lets_the_rest_through() {
    let text = format!("\"{}\"\nlet a = 1;\n", "x".repeat(LONGEST_COLORED));
    let mut edited = Edited::new("rs", &text);
    edited.document.parse(&edited.text, UNLIMITED);
    assert_eq!(edited.document.spans(0), []);
    assert_eq!(edited.document.spans(1)[0].color, "keyword");
}

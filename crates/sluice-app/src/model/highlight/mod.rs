//! Syntax colors for the editor. The kit's own highlighter parses the whole file on every
//! key; this one parses what an edit changed, within a few milliseconds, and does the rest
//! in the background.

mod document;
mod scopes;

use std::{cell::RefCell, ops::Range, rc::Rc, sync::LazyLock, time::Duration};

use gpui_kit::{
    AppContext as _, Context, HighlightStyle, SharedString, Task, Window,
    base::input::{
        EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
        InputHighlighterFactory, Rope, RopeExt as _,
    },
};
use syntect::parsing::{SyntaxReference, SyntaxSet};

use document::{Budget, Document, LONGEST_COLORED};

#[cfg(test)]
pub(crate) use scopes::COLOR_NAMES;

/// Reading the syntax definitions takes tens of milliseconds, so it happens once, when the
/// first file gets colors.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// What a key may spend on colors before the screen is drawn.
const KEY: Budget = Budget {
    time: Duration::from_millis(4),
    longest: 2_000,
};

/// One piece of the work in the background, after which the screen is drawn again.
const PIECE: Budget = Budget {
    time: Duration::from_millis(30),
    longest: LONGEST_COLORED,
};

/// What a whole text may take, which happens in the background.
const WHOLE: Budget = Budget {
    time: Duration::from_millis(500),
    longest: LONGEST_COLORED,
};

/// Hands the kit's editor our highlighter. A language is named like the syntax itself or
/// like a file ending, and one syntect does not know stays plain.
pub(crate) fn highlighter_factory() -> InputHighlighterFactory {
    Rc::new(|language| {
        let highlighter = Highlighter::new(language, syntax(language)?);
        Some(Box::new(highlighter))
    })
}

fn syntax(language: &str) -> Option<&'static SyntaxReference> {
    // Names first: as an ending, `C` would be C++.
    let syntax = SYNTAXES
        .find_syntax_by_name(language)
        .or_else(|| SYNTAXES.find_syntax_by_token(language))?;
    (syntax.name != SYNTAXES.find_syntax_plain_text().name).then_some(syntax)
}

/// The colored parts of a whole text by their places in it, for views that are not the
/// editor. `language` is named as for the editor.
pub(crate) fn spans_of(language: &str, text: &str) -> Vec<(Range<usize>, &'static str)> {
    let Some(syntax) = syntax(language) else {
        return Vec::new();
    };
    let text = Rope::from(text);
    let mut document = Document::new(syntax);
    document.fit(text.lines_len());
    document.parse(&text, WHOLE);
    let mut spans = Vec::new();
    for row in 0..text.lines_len() {
        let line = text.line_start_offset(row);
        let parts = document.spans(row).iter();
        spans.extend(parts.map(|span| (line + span.start..line + span.end, span.color)));
    }
    spans
}

struct Highlighter {
    language: SharedString,
    document: Rc<RefCell<Document>>,
    /// The text the colors belong to.
    text: Rope,
    /// Colors the lines a key left over. Dropping it stops that.
    rest: Option<Task<()>>,
}

impl Highlighter {
    fn new(language: &str, syntax: &SyntaxReference) -> Self {
        Self {
            language: language.to_owned().into(),
            document: Rc::new(RefCell::new(Document::new(syntax))),
            text: Rope::new(),
            rest: None,
        }
    }

    fn catch_up(&mut self, window: &mut Window, cx: &mut Context<EditorState>) {
        let mut document = self.document.borrow_mut();
        document.fit(self.text.lines_len());
        document.parse(&self.text, KEY);
        let pending = document.pending();
        drop(document);
        self.rest = pending.then(|| self.color_rest(window, cx));
    }

    fn color_rest(&self, window: &mut Window, cx: &mut Context<EditorState>) -> Task<()> {
        let document = Rc::clone(&self.document);
        let text = self.text.clone();
        cx.spawn_in(window, async move |editor, cx| {
            loop {
                let mut copy = document.borrow().clone();
                if !copy.pending() {
                    break;
                }
                let text = text.clone();
                let parsed = cx.background_spawn(async move {
                    copy.parse(&text, PIECE);
                    copy
                });
                // An edit in the meantime drops this task here, so an outdated copy is
                // never put back.
                *document.borrow_mut() = parsed.await;
                if editor.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
    }
}

impl InputHighlighter for Highlighter {
    fn language(&self) -> SharedString {
        self.language.clone()
    }

    fn update(
        &mut self,
        edit: Option<InputEdit>,
        text: &Rope,
        _folding: bool,
        window: &mut Window,
        cx: &mut Context<EditorState>,
    ) {
        if let Some(edit) = edit {
            self.document.borrow_mut().edit(&edit);
        }
        self.text = text.clone();
        self.catch_up(window, cx);
    }

    fn update_batch(
        &mut self,
        edits: &[(InputEdit, Rope)],
        _folding: bool,
        window: &mut Window,
        cx: &mut Context<EditorState>,
    ) {
        let Some((_, text)) = edits.last() else {
            return;
        };
        for (edit, _) in edits {
            self.document.borrow_mut().edit(edit);
        }
        self.text = text.clone();
        self.catch_up(window, cx);
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        let document = self.document.borrow();
        let mut runs = Vec::new();
        let mut cursor = range.start;
        for row in self.text.offset_to_point(range.start).row..self.text.lines_len() {
            let line = self.text.line_start_offset(row);
            if line >= range.end {
                break;
            }
            for span in document.spans(row) {
                let start = (line + span.start).max(cursor);
                let end = (line + span.end).min(range.end);
                if start >= end {
                    continue;
                }
                if cursor < start {
                    runs.push((cursor..start, HighlightStyle::default()));
                }
                let style = resolver.style(span.color).unwrap_or_default();
                runs.push((start..end, style));
                cursor = end;
            }
        }
        if cursor < range.end {
            runs.push((cursor..range.end, HighlightStyle::default()));
        }
        runs
    }

    /// No folding: without a syntax tree it would only be guessed.
    fn fold_ranges(&self, _: &Rope) -> Vec<FoldRange> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests;

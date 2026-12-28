//! The lines of two versions, side by side or below each other: the kit's `Diff` with our
//! colors and without its own texts.

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Styled as _, Window,
    base::{TestSupportExt as _, input::HighlightStyleResolver},
    component::diff::{Diff, DiffFile, DiffHunkSeparator, DiffMode, DiffState},
    div,
};

use super::code_editor::without_ligatures;
use crate::{model::spans_of, theme};

/// The lines on screen and how far they are scrolled.
pub type DiffLines = DiffState;

fn files(patch: &str, syntax: Option<&str>) -> Vec<DiffFile> {
    let files = DiffFile::parse(patch).unwrap_or_else(|error| {
        // We wrote the patch ourselves.
        tracing::error!(%error, "the differences cannot be read");
        Vec::new()
    });
    let language = syntax.unwrap_or("txt").to_owned();
    let colored = |file: DiffFile| file.with_language(language.clone());
    files.into_iter().map(colored).collect()
}

fn mode(split: bool) -> DiffMode {
    if split {
        DiffMode::Split
    } else {
        DiffMode::Unified
    }
}

/// The lines of `patch`, colored as `syntax`.
pub fn diff_lines<T: 'static>(
    patch: &str,
    syntax: Option<&str>,
    split: bool,
    cx: &mut Context<T>,
) -> Entity<DiffLines> {
    let colors = Arc::clone(&gpui_kit::component::Theme::global(cx).highlight_theme);
    let files = files(patch, syntax);
    cx.new(|cx| {
        DiffState::new(files, cx)
            .with_context_lines(None)
            .with_mode(mode(split))
            .with_syntax_highlighter(move |language, text| {
                let spans = spans_of(language, text).into_iter();
                spans
                    .filter_map(|(range, color)| Some((range, colors.style(color)?)))
                    .collect()
            })
    })
}

/// Shows another patch of the same file.
pub fn set_patch<T>(
    lines: &Entity<DiffLines>,
    patch: &str,
    syntax: Option<&str>,
    cx: &mut Context<T>,
) {
    let files = files(patch, syntax);
    lines.update(cx, |lines, cx| lines.set_files(files, cx));
}

/// Puts the two versions side by side, or below each other.
pub fn set_split<T>(lines: &Entity<DiffLines>, split: bool, cx: &mut Context<T>) {
    lines.update(cx, |lines, cx| lines.set_mode(mode(split), cx));
}

/// Scrolls to the next change, or to the one before.
pub fn step_change<T>(lines: &Entity<DiffLines>, forward: bool, cx: &mut Context<T>) {
    lines.update(cx, |lines, cx| {
        if forward {
            lines.next_change(cx);
        } else {
            lines.previous_change(cx);
        }
    });
}

/// Where the keyboard scrolls the lines.
pub fn diff_focus(lines: &Entity<DiffLines>, cx: &App) -> FocusHandle {
    lines.read(cx).focus_handle(cx)
}

/// The lines, filling the room they get.
#[derive(IntoElement)]
pub struct DiffText {
    lines: Entity<DiffLines>,
}

impl DiffText {
    /// The view of `lines`.
    #[must_use]
    pub fn new(lines: &Entity<DiffLines>) -> Self {
        Self {
            lines: lines.clone(),
        }
    }
}

impl RenderOnce for DiffText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let surface = theme::current(cx).colors.code_surface();
        let diff = Diff::new(&self.lines)
            // The head and the other separators of the kit have English texts.
            .header_visible(false)
            .hunk_separator(DiffHunkSeparator::Simple)
            .size_full()
            .bg(surface);
        div()
            .id("diff-text")
            .test_support()
            .flex_1()
            .min_h_0()
            .font_features(without_ligatures())
            .child(diff)
    }
}

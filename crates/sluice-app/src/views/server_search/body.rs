//! Below the search bar: the hits, or what there is to say instead.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};
use sluice_core::{EntryKind, FileKind, LookIn, SearchHit, SearchQuestion};

use super::{ServerSearchView, Stage};
use crate::{
    components::{
        ActionButton, ButtonKind, SearchRow, icon, progress_bar, search_hits, state_screen,
    },
    model::{FoundRow, below},
    strings, theme,
};

impl ServerSearchView {
    pub(super) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let content = match &self.stage {
            Stage::Before => self.before(cx),
            Stage::Lost if self.found.is_empty() => Self::ended_early(
                strings::SEARCH_LOST.get(),
                strings::SEARCH_LOST_DETAIL.into(),
                cx,
            ),
            Stage::Failed(reason) if self.found.is_empty() => {
                Self::ended_early(strings::SEARCH_FAILED.get(), reason.clone(), cx)
            }
            _ if !self.found.is_empty() => self.hits(cx),
            Stage::Running => {
                let bar = progress_bar(0.4, cx);
                state_screen(
                    "search-running",
                    Some(bar),
                    strings::SEARCHING,
                    [],
                    vec![],
                    cx,
                )
            }
            Stage::Stopped => Self::ended_early(
                strings::SEARCH_LOST_DETAIL.get(),
                SharedString::default(),
                cx,
            ),
            // With hits, the two that could not go on are told below them.
            Stage::Done | Stage::Full | Stage::Lost | Stage::Failed(_) => self.nothing(cx),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .id("search-results")
            .role(Role::Group)
            .aria_label(strings::SEARCH_SERVER.get())
            .track_focus(&self.list_focus)
            .child(content)
            .into_any_element()
    }

    fn before(&self, cx: &App) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let picture = icon("find", muted).size(px(28.)).into_any_element();
        let detail = strings::search_start(self.place.folder.as_str());
        state_screen(
            "search-before",
            Some(picture),
            strings::SEARCH_WHAT,
            [detail.into()],
            vec![],
            cx,
        )
    }

    fn nothing(&self, cx: &App) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let picture = icon("find", muted).size(px(28.)).into_any_element();
        let folder = self.place.folder.as_str();
        let detail = self.asked.as_ref().map(|asked| match asked.look_in {
            LookIn::Names => strings::no_name(folder, &asked.text),
            LookIn::Contents => strings::no_line(folder, &asked.text),
        });
        state_screen(
            "search-nothing",
            Some(picture),
            strings::NOTHING_FOUND,
            detail.map(SharedString::from),
            vec![],
            cx,
        )
    }

    /// Why there is nothing more to see, with another try.
    fn ended_early(
        heading: &'static str,
        detail: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let warning = theme::current(cx).colors.status_changed;
        let picture = icon("warn", warning).size(px(28.)).into_any_element();
        let again = ActionButton::new("search-again", strings::TRY_AGAIN, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)));
        let detail = Some(detail).filter(|detail| !detail.is_empty());
        state_screen(
            "search-ended",
            Some(picture),
            heading,
            detail,
            vec![again],
            cx,
        )
    }

    fn hits(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let pick = view.clone();
        search_hits(
            self.found.rows().len(),
            self.current,
            &self.scroll,
            move |index, cx| view.read(cx).row(index),
            move |index, _, cx| {
                pick.update(cx, |this, cx| this.pick(index, cx));
            },
        )
    }

    fn row(&self, index: usize) -> Option<SearchRow> {
        let asked = self.asked.as_ref()?;
        let row = match *self.found.rows().get(index)? {
            FoundRow::File { first, lines } => SearchRow::File {
                path: below(&self.place.folder, self.found.hit(first)?.path())
                    .to_owned()
                    .into(),
                hits: strings::hits_of_file(lines).into(),
            },
            FoundRow::Hit(at) => match self.found.hit(at)? {
                SearchHit::Name { path, kind } => {
                    let written = below(&self.place.folder, path);
                    name_row(asked, written, path.name(), *kind)
                }
                SearchHit::Line { number, line, .. } => line_row(asked, *number, line),
            },
        };
        Some(row)
    }
}

/// A name hit, written from the searched folder on, with the typed text marked in its name.
fn name_row(asked: &SearchQuestion, written: &str, name: &str, kind: EntryKind) -> SearchRow {
    let before = written.len().saturating_sub(name.len());
    let marks = asked.marks(name).into_iter();
    SearchRow::Name {
        kind: FileKind::of(name, kind == EntryKind::Folder),
        path: written.to_owned().into(),
        marks: marks
            .map(|mark| before + mark.start..before + mark.end)
            .collect(),
    }
}

/// A line hit, without its indentation.
fn line_row(asked: &SearchQuestion, number: u64, line: &str) -> SearchRow {
    let text = line.trim_start().replace('\t', " ");
    let marks = asked.marks(&text);
    SearchRow::Line {
        number: number.to_string().into(),
        text: text.into(),
        marks,
    }
}

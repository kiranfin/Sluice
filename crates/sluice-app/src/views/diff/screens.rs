//! What the view shows: the lines with a label for each side, or why there are none.

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, Rgba, SharedString,
    Styled as _, div, px,
};
use jiff::tz::TimeZone;

use super::{DiffView, Lines, Open, Stage};
use crate::{
    components::{ActionButton, ButtonKind, DiffText, icon, state_screen},
    format,
    model::{Difference, Unread, Version, Versions},
    strings, theme,
};

/// Size and date of a version, as far as they are known.
fn facts(version: &Version) -> String {
    let Some(stamp) = version.stamp else {
        return String::new();
    };
    let date = stamp.modified.map_or_else(String::new, |modified| {
        format::date(modified, crate::model::now(), &TimeZone::system())
    });
    strings::side_facts(&format::size(stamp.size), &date)
}

/// Why there are no lines: a heading and what explains it.
pub(super) struct Note {
    /// Which of the reasons, for tests.
    id: &'static str,
    heading: &'static str,
    details: Vec<SharedString>,
}

impl Note {
    /// Whether the two hold the same, so that there is nothing to bring back.
    pub(super) fn is_same(&self) -> bool {
        self.id == "diff-same"
    }
}

/// The stage for two versions that have no lines to show.
pub(super) fn note(found: &Difference, versions: &Versions) -> Stage {
    let (old, new) = (&versions.old, &versions.new);
    let (id, heading, mut details) = match found {
        Difference::TooLarge => (
            "diff-too-large",
            strings::DIFF_TOO_LARGE,
            vec![strings::DIFF_TOO_LARGE_BODY.to_owned()],
        ),
        Difference::NotText => (
            "diff-not-text",
            strings::DIFF_NOT_TEXT,
            vec![strings::DIFF_NOT_TEXT_BODY.to_owned()],
        ),
        Difference::Stored(notes) => {
            let text = |&note| strings::note_text(note, &old.title, &new.title);
            let mut details: Vec<_> = notes.iter().map(text).collect();
            details.push(strings::DIFF_SAME_TEXT.to_owned());
            ("diff-stored", strings::only_stored(notes), details)
        }
        Difference::Same | Difference::Lines { .. } => (
            "diff-same",
            strings::DIFF_SAME,
            vec![strings::DIFF_SAME_BODY.to_owned()],
        ),
    };
    for side in [old, new] {
        details.push(format!("{}: {}", side.title, facts(side)));
    }
    Stage::Note(Note {
        id,
        heading,
        details: details.into_iter().map(SharedString::from).collect(),
    })
}

/// Why a version could not be read, for the user.
pub(super) fn unread(error: &Unread) -> SharedString {
    match error {
        Unread::Server(error) => strings::transfer_error(error),
        Unread::Local(_) => strings::DIFF_UNREADABLE.into(),
    }
}

/// The name of one side over its column.
fn label(version: &Version, dot: Rgba, cx: &Context<DiffView>) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .child(div().size(px(8.)).flex_shrink_0().rounded(px(2.)).bg(dot))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(version.title.clone()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_color(c.muted)
                .child(facts(version)),
        )
        .into_any_element()
}

fn lines(versions: &Versions, lines: &Lines, cx: &Context<DiffView>) -> AnyElement {
    let c = &theme::current(cx).colors;
    let labels = div()
        .h(px(34.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(c.line)
        .text_size(px(12.))
        .child(label(&versions.old, c.bad, cx))
        .child(label(&versions.new, c.ok, cx));
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(labels)
        .child(DiffText::new(&lines.text))
        .into_any_element()
}

impl DiffView {
    pub(super) fn body(open: &Open, cx: &mut Context<Self>) -> AnyElement {
        match &open.stage {
            Stage::Loading => Self::loading(cx),
            Stage::Failed(reason) => Self::failed(reason.clone(), cx),
            Stage::Note(note) => {
                let muted = theme::current(cx).colors.muted;
                let picture = icon("diff", muted).size(px(28.)).into_any_element();
                let details = note.details.clone();
                state_screen(
                    note.id,
                    Some(picture),
                    note.heading,
                    details,
                    Vec::new(),
                    cx,
                )
            }
            Stage::Lines(found) => lines(&open.versions, found, cx),
        }
    }

    fn loading(cx: &Context<Self>) -> AnyElement {
        let cancel = ActionButton::new("diff-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        state_screen(
            "diff-loading",
            None,
            strings::DIFF_LOADING,
            [],
            vec![cancel],
            cx,
        )
    }

    fn failed(reason: SharedString, cx: &Context<Self>) -> AnyElement {
        let bad = theme::current(cx).colors.bad;
        let retry = ActionButton::new("diff-retry", strings::RETRY, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.retry(window, cx)));
        state_screen(
            "diff-failed",
            Some(icon("warn", bad).size(px(28.)).into_any_element()),
            strings::DIFF_FAILED,
            [reason],
            vec![retry],
            cx,
        )
    }
}

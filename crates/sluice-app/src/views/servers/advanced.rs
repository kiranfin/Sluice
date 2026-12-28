//! The part of the form that most servers do not need, folded away below "Erweitert".

use std::cell::Cell;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, ScrollHandle, Styled as _, div,
};

use super::{
    Servers,
    commands::{ERROR_ROW, about_commands},
};
use crate::{
    components::{CheckRow, GroupHeading, TextField, form_row},
    strings, theme,
};

/// What to bring into sight the next time the form is drawn.
#[derive(Debug, Clone, Copy)]
pub(super) enum Reveal {
    /// The top of the part.
    Heading,
    /// The row that says what is wrong.
    Error,
}

/// Whether the part is open, and where the form is scrolled to.
#[derive(Default)]
pub(super) struct Advanced {
    open: bool,
    pub(super) scroll: ScrollHandle,
    /// Kept until the form is drawn, which is when the place of a row is known.
    reveal: Cell<Option<Reveal>>,
}

impl Advanced {
    pub(super) fn open(&mut self, reveal: Reveal) {
        self.open = true;
        self.reveal.set(Some(reveal));
    }

    /// What the heading does. Unfolding brings the rows into sight, as they would else
    /// appear below the end of the form.
    fn toggle(&mut self) {
        if self.open {
            self.open = false;
        } else {
            self.open(Reveal::Heading);
        }
    }

    /// Scrolls to what was asked for. `heading` is its place among the rows of the form,
    /// `error` the place of the error among the rows below it.
    pub(super) fn scroll_to(&self, heading: usize, error: Option<usize>) {
        match (self.reveal.take(), error) {
            (Some(Reveal::Heading), _) => self.scroll.scroll_to_top_of_item(heading),
            (Some(Reveal::Error), Some(error)) => self.scroll.scroll_to_item(heading + 1 + error),
            _ => {}
        }
    }
}

/// Whether what is wrong with the form is told under "Erweitert".
pub(super) fn about_advanced(error: &str) -> bool {
    error == strings::BAD_WEB_ADDRESS || about_commands(error)
}

impl Servers {
    /// The heading that folds the part and says how much of it is in use.
    pub(super) fn advanced_heading(&self, cx: &mut Context<Self>) -> AnyElement {
        let used = self.form.draft(cx).advanced_in_use();
        let toggle = cx.listener(|this, _, _, cx| {
            this.advanced.toggle();
            cx.notify();
        });
        let label = strings::advanced(used);
        GroupHeading::new("advanced", label, !self.advanced.open, toggle).into_any_element()
    }

    /// The rows of the part and, if one of them says what is wrong, which one.
    pub(super) fn advanced_rows(&self, cx: &mut Context<Self>) -> (Vec<AnyElement>, Option<usize>) {
        if !self.advanced.open {
            return (Vec::new(), None);
        }
        let mut error = None;
        let mut rows = self.jump_rows(cx);
        let web = TextField::new("web-address", strings::FIELD_WEB, &self.form.web_address);
        rows.push(web.in_row().into_any_element());
        if let Some(wrong) = self.web_error(cx) {
            error = Some(rows.len());
            rows.push(wrong);
        }
        rows.extend(self.saved_folder_rows(cx));
        let ignore = TextField::new("ignore", strings::FIELD_IGNORE, &self.form.ignore);
        rows.push(
            ignore
                .in_row()
                .note(strings::IGNORE_NOTE)
                .into_any_element(),
        );
        rows.extend(self.save_rows(cx));
        rows.extend(self.versions_rows(cx));
        if self.form.error.is_some_and(about_commands) {
            error = Some(rows.len() + ERROR_ROW);
        }
        rows.extend(self.command_rows(cx));
        (rows, error)
    }

    /// A wrong web address is told below the field it is typed into.
    fn web_error(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let error = self.form.error?;
        let bad = theme::current(cx).colors.bad;
        let said = form_row("", div().text_color(bad).child(error));
        (error == strings::BAD_WEB_ADDRESS).then_some(said)
    }

    /// The tick for upload on save, which stays out of reach where it cannot work.
    fn save_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let draft = self.form.draft(cx);
        let possible = draft.may_upload_on_save();
        let note = if draft.ticks.production {
            strings::SAVE_NOT_LIVE
        } else if possible {
            strings::SAVE_NOTE
        } else {
            strings::SAVE_NEEDS_PAIR
        };
        let flip = cx.listener(|this, _, _, cx| {
            this.form.ticks.upload_on_save = !this.form.ticks.upload_on_save;
            cx.notify();
        });
        let checked = possible && draft.ticks.upload_on_save;
        let row = CheckRow::new("upload-on-save", strings::UPLOAD_ON_SAVE, checked, flip);
        let muted = theme::current(cx).colors.muted;
        let note = div().text_color(muted).child(note);
        [form_row("", row.enabled(possible)), form_row("", note)]
    }

    fn versions_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        Self::ticked_rows(
            (
                "keep-versions",
                strings::SERVER_KEEPS_VERSIONS,
                strings::SERVER_VERSIONS_NOTE,
            ),
            self.form.ticks.versions,
            |form| &mut form.ticks.versions,
            cx,
        )
    }
}

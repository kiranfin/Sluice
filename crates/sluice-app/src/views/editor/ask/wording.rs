//! The words of the questions and what their buttons stand for.

use crate::{components::ButtonKind, strings};

#[derive(Debug, Clone, Copy)]
pub(super) enum Answer {
    SaveAndClose,
    SaveAll,
    Discard,
    DiscardAll,
    Utf8,
    KeepBoth,
    Overwrite,
    Back,
}

type Button = (&'static str, &'static str, ButtonKind, Answer);

/// The words of one question. Escape and the cross lead back to the text.
pub(super) struct Wording {
    pub(super) title: String,
    pub(super) body: Vec<String>,
    /// The main one first.
    pub(super) buttons: Vec<Button>,
    /// Whether it is about a live server.
    pub(super) live: bool,
}

/// Save, discard or go on, for one file or for several.
fn keep_or_not(label: &'static str, save: Answer, discard: Answer) -> Vec<Button> {
    let (main, danger) = (ButtonKind::Primary, ButtonKind::SecondaryDanger);
    let back = ButtonKind::Secondary;
    vec![
        ("dialog-confirm", label, main, save),
        ("dialog-discard", strings::DISCARD, danger, discard),
        ("dialog-cancel", strings::RESUME, back, Answer::Back),
    ]
}

pub(super) fn unsaved(name: &str, live: bool) -> Wording {
    Wording {
        title: strings::unsaved_text_title(name),
        body: vec![strings::UNSAVED_TEXT_BODY.to_owned()],
        buttons: keep_or_not(
            strings::SAVE_AND_CLOSE,
            Answer::SaveAndClose,
            Answer::Discard,
        ),
        live,
    }
}

pub(super) fn several(count: usize) -> Wording {
    Wording {
        title: strings::unsaved_files_title(count),
        body: vec![strings::UNSAVED_FILES_BODY.to_owned()],
        buttons: keep_or_not(
            strings::SAVE_ALL_AND_CLOSE,
            Answer::SaveAll,
            Answer::DiscardAll,
        ),
        // Each live file says so in the list.
        live: false,
    }
}

pub(super) fn unmappable(missing: &[char]) -> Wording {
    let (main, label) = (ButtonKind::Primary, strings::USE_UTF8);
    let back = ButtonKind::Secondary;
    Wording {
        title: strings::UNMAPPABLE_TITLE.to_owned(),
        body: vec![strings::unmappable(missing), strings::UTF8_MEANS.to_owned()],
        buttons: vec![
            ("dialog-confirm", label, main, Answer::Utf8),
            ("dialog-cancel", strings::BACK, back, Answer::Back),
        ],
        live: false,
    }
}

pub(super) fn changed(name: &str) -> Wording {
    let (main, danger) = (ButtonKind::Primary, ButtonKind::SecondaryDanger);
    let back = ButtonKind::Secondary;
    Wording {
        title: strings::outside_title(name),
        body: vec![strings::OUTSIDE_BODY.to_owned()],
        buttons: vec![
            ("dialog-confirm", strings::KEEP_BOTH, main, Answer::KeepBoth),
            (
                "dialog-discard",
                strings::OVERWRITE,
                danger,
                Answer::Overwrite,
            ),
            ("dialog-cancel", strings::CANCEL, back, Answer::Back),
        ],
        live: false,
    }
}

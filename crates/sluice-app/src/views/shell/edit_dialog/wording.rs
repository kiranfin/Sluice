//! The words and buttons of each question about an edit.

use gpui_kit::SharedString;
use jiff::tz::TimeZone;
use sluice_remote::DirectWrite;

use crate::{
    components::ButtonKind,
    format,
    model::{Edit, EditState, LocalEdit, now},
    strings,
};

/// What a button of a question stands for.
#[derive(Debug, Clone, Copy)]
pub(super) enum Answer {
    KeepBoth(u64),
    Overwrite(u64),
    WriteDirectly(u64),
    UseRoot(u64),
    DeclineRoot(u64),
    Hold(u64),
    Finish(bool),
    Resume(u64),
    Discard(u64),
    Later(u64),
    Differences(u64),
}

pub(super) type Button = (&'static str, &'static str, ButtonKind, Answer);

/// The words of one question.
pub(super) struct Wording {
    pub(super) title: String,
    pub(super) body: Vec<SharedString>,
    /// The main one first, without the one that dismisses.
    pub(super) buttons: Vec<Button>,
    /// What Escape, the cross and the last button do.
    pub(super) dismiss: (&'static str, Answer),
    /// The edit whose differences can be looked at before answering.
    pub(super) differences: Option<u64>,
    /// Three buttons need more room than a question has.
    pub(super) wide: bool,
    /// Whether it is marked as a question about a live server.
    pub(super) live: bool,
}

fn main(label: &'static str, kind: ButtonKind, answer: Answer) -> Button {
    ("dialog-confirm", label, kind, answer)
}

pub(super) fn conflict(edit: &Edit, kept: bool) -> Wording {
    let (id, name, server) = (edit.id, edit.name(), edit.server_name.as_str());
    let dismiss = (strings::CANCEL.get(), Answer::Hold(id));
    let EditState::Conflict(Some(found)) = &edit.state else {
        let again = main(
            strings::RECREATE.get(),
            ButtonKind::Primary,
            Answer::Overwrite(id),
        );
        return Wording {
            title: strings::gone_title(name, server),
            body: vec![strings::GONE_BODY.into()],
            buttons: vec![again],
            dismiss,
            differences: None,
            wide: false,
            live: false,
        };
    };
    let when = found.modified.map_or_else(String::new, |modified| {
        format::date(modified, now(), &TimeZone::system())
    });
    let now_there = strings::on_server_now(&when, &format::size(found.size));
    let overwrite = (
        "dialog-overwrite",
        strings::OVERWRITE.get(),
        ButtonKind::Danger,
        Answer::Overwrite(id),
    );
    let keep = main(
        strings::KEEP_BOTH.get(),
        ButtonKind::Primary,
        Answer::KeepBoth(id),
    );
    Wording {
        title: strings::conflict_title(name, server),
        body: vec![
            if kept {
                strings::CONFLICT_BODY_KEPT.into()
            } else {
                strings::CONFLICT_BODY.into()
            },
            now_there.into(),
        ],
        buttons: vec![keep, overwrite],
        dismiss,
        differences: Some(id),
        wide: false,
        live: false,
    }
}

pub(super) fn direct(edit: &Edit, offers_root: bool) -> Wording {
    let reason = match edit.state {
        EditState::AwaitsDirect(reason) => reason,
        _ => DirectWrite::ClosedFolder,
    };
    let names = [edit.name().to_owned()];
    let answer = Answer::WriteDirectly(edit.id);
    let mut body = vec![strings::direct_body(reason).into()];
    let mut buttons = vec![main(
        strings::WRITE_DIRECTLY.get(),
        ButtonKind::Danger,
        answer,
    )];
    if offers_root {
        body.push(strings::ROOT_WRITES_BESIDE.into());
        buttons.push((
            "dialog-root",
            strings::SAVE_AS_ROOT.get(),
            ButtonKind::Secondary,
            Answer::UseRoot(edit.id),
        ));
    }
    body.push(strings::DIRECT_ONCE.into());
    Wording {
        title: strings::direct_title(&names, &edit.server_name),
        body,
        buttons,
        dismiss: (strings::CANCEL.get(), Answer::Hold(edit.id)),
        differences: None,
        wide: offers_root,
        live: false,
    }
}

/// For a file that another program edits and only `sudo` can go on with.
pub(super) fn root(edit: &Edit) -> Wording {
    let (id, name) = (edit.id, edit.name());
    let (title, body, label) = if edit.has_arrived() {
        let title = strings::root_save_title(name);
        (title, strings::ROOT_SAVE_BODY, strings::SAVE_AS_ROOT)
    } else {
        let title = strings::root_open_title(name);
        (title, strings::ROOT_OPEN_BODY, strings::OPEN_AS_ROOT)
    };
    Wording {
        title,
        body: vec![body.into()],
        buttons: vec![main(label.get(), ButtonKind::Primary, Answer::UseRoot(id))],
        dismiss: (strings::CANCEL.get(), Answer::DeclineRoot(id)),
        differences: None,
        wide: false,
        live: false,
    }
}

pub(super) fn finish(edit: &Edit) -> Wording {
    let end = main(
        strings::FINISH_EDIT.get(),
        ButtonKind::Danger,
        Answer::Finish(true),
    );
    Wording {
        title: strings::finish_title(edit.name()),
        body: vec![strings::FINISH_BODY.into()],
        buttons: vec![end],
        dismiss: (strings::CANCEL.get(), Answer::Finish(false)),
        differences: None,
        wide: false,
        live: false,
    }
}

fn discard(id: u64) -> Button {
    (
        "dialog-discard",
        strings::DISCARD.get(),
        ButtonKind::SecondaryDanger,
        Answer::Discard(id),
    )
}

/// Unsaved text of a file of this PC.
pub(super) fn leftover_local(edit: &LocalEdit) -> Wording {
    let id = edit.id;
    let resume = main(
        strings::RESUME.get(),
        ButtonKind::Primary,
        Answer::Resume(id),
    );
    let path = edit.path.display().to_string();
    Wording {
        title: strings::leftover_local_title(edit.name()),
        body: vec![strings::leftover_local_body(&path).into()],
        buttons: vec![resume, discard(id)],
        dismiss: (strings::LATER.get(), Answer::Later(id)),
        differences: None,
        wide: false,
        live: false,
    }
}

pub(super) fn leftover(edit: &Edit, server_known: bool) -> Wording {
    let (id, server) = (edit.id, edit.server_name.as_str());
    let (body, buttons) = if server_known {
        let resume = main(
            strings::RESUME.get(),
            ButtonKind::Primary,
            Answer::Resume(id),
        );
        let body = strings::leftover_body(server, edit.remote.as_str());
        (body, vec![resume, discard(id)])
    } else {
        let file = edit.kept_at().display().to_string();
        (strings::leftover_orphan(server, &file), vec![discard(id)])
    };
    Wording {
        title: strings::leftover_title(edit.name()),
        body: vec![body.into()],
        buttons,
        dismiss: (strings::LATER.get(), Answer::Later(id)),
        differences: None,
        wide: false,
        live: false,
    }
}

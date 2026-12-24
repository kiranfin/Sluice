//! The questions about files in the editor. They lie above the window whatever tab is on
//! screen, because a save can happen while the user looks elsewhere.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div,
};
use jiff::tz::TimeZone;
use sluice_remote::DirectWrite;

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, Link},
    format,
    model::{Edit, EditQuestion, EditState, now},
    strings, theme,
    views::diff::Opener,
};

/// What a button of a question stands for.
#[derive(Debug, Clone, Copy)]
enum Answer {
    KeepBoth(u64),
    Overwrite(u64),
    WriteDirectly(u64),
    Hold(u64),
    Finish(bool),
    Resume(u64),
    Discard(u64),
    Later(u64),
    Differences(u64),
}

type Button = (&'static str, &'static str, ButtonKind, Answer);

/// The words of one question.
struct Wording {
    title: String,
    body: Vec<SharedString>,
    /// The main one first, without the one that dismisses.
    buttons: Vec<Button>,
    /// What Escape, the cross and the last button do.
    dismiss: (&'static str, Answer),
    /// The edit whose differences can be looked at before answering.
    differences: Option<u64>,
}

fn main(label: &'static str, kind: ButtonKind, answer: Answer) -> Button {
    ("dialog-confirm", label, kind, answer)
}

fn conflict(edit: &Edit, kept: bool) -> Wording {
    let (id, name, server) = (edit.id, edit.name(), edit.server_name.as_str());
    let dismiss = (strings::CANCEL, Answer::Hold(id));
    let EditState::Conflict(Some(found)) = &edit.state else {
        let again = main(
            strings::RECREATE,
            ButtonKind::Primary,
            Answer::Overwrite(id),
        );
        return Wording {
            title: strings::gone_title(name, server),
            body: vec![strings::GONE_BODY.into()],
            buttons: vec![again],
            dismiss,
            differences: None,
        };
    };
    let when = found.modified.map_or_else(String::new, |modified| {
        format::date(modified, now(), &TimeZone::system())
    });
    let now_there = strings::on_server_now(&when, &format::size(found.size));
    let overwrite = (
        "dialog-overwrite",
        strings::OVERWRITE,
        ButtonKind::Danger,
        Answer::Overwrite(id),
    );
    let keep = main(
        strings::KEEP_BOTH,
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
    }
}

fn direct(edit: &Edit) -> Wording {
    let reason = match edit.state {
        EditState::AwaitsDirect(reason) => reason,
        _ => DirectWrite::ClosedFolder,
    };
    let names = [edit.name().to_owned()];
    let answer = Answer::WriteDirectly(edit.id);
    Wording {
        title: strings::direct_title(&names, &edit.server_name),
        body: vec![
            strings::direct_body(reason).into(),
            strings::DIRECT_ONCE.into(),
        ],
        buttons: vec![main(strings::WRITE_DIRECTLY, ButtonKind::Danger, answer)],
        dismiss: (strings::CANCEL, Answer::Hold(edit.id)),
        differences: None,
    }
}

fn finish(edit: &Edit) -> Wording {
    let end = main(
        strings::FINISH_EDIT,
        ButtonKind::Danger,
        Answer::Finish(true),
    );
    Wording {
        title: strings::finish_title(edit.name()),
        body: vec![strings::FINISH_BODY.into()],
        buttons: vec![end],
        dismiss: (strings::CANCEL, Answer::Finish(false)),
        differences: None,
    }
}

fn leftover(edit: &Edit, server_known: bool) -> Wording {
    let (id, server) = (edit.id, edit.server_name.as_str());
    let discard = (
        "dialog-discard",
        strings::DISCARD,
        ButtonKind::SecondaryDanger,
        Answer::Discard(id),
    );
    let (body, buttons) = if server_known {
        let resume = main(strings::RESUME, ButtonKind::Primary, Answer::Resume(id));
        let body = strings::leftover_body(server, edit.remote.as_str());
        (body, vec![resume, discard])
    } else {
        let file = edit.kept_at().display().to_string();
        (strings::leftover_orphan(server, &file), vec![discard])
    };
    Wording {
        title: strings::leftover_title(edit.name()),
        body: vec![body.into()],
        buttons,
        dismiss: (strings::LATER, Answer::Later(id)),
        differences: None,
    }
}

impl Shell {
    fn wording(&self, question: EditQuestion, cx: &Context<Self>) -> Option<Wording> {
        let edits = self.edits.read(cx);
        Some(match question {
            EditQuestion::Conflict(id) => {
                let edit = edits.item(id)?;
                let kept = matches!(edit.state, EditState::Conflict(Some(found))
                    if self.catalog.read(cx).keeps(&edit.server, found.size));
                conflict(edit, kept)
            }
            EditQuestion::Direct(id) => direct(edits.item(id)?),
            EditQuestion::Finish(id) => finish(edits.item(id)?),
            EditQuestion::Leftover(id) => {
                let edit = edits.item(id)?;
                let known = self.catalog.read(cx).server(&edit.server).is_some();
                leftover(edit, known)
            }
        })
    }

    /// The open question about an edit, unless another dialog is in front. Also moves the
    /// keyboard into the dialog and back.
    pub(super) fn edit_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let question = self.edits.read(cx).question();
        let question = question.filter(|_| !self.asks_first(cx));
        let wording = question.and_then(|question| self.wording(question, cx));
        match (&wording, self.edit_return.is_some()) {
            (Some(_), false) => {
                self.edit_return = window.focused(cx).or_else(|| Some(self.edit_focus.clone()));
                let focus = self.edit_focus.clone();
                // After this frame, so that the dialog is there to take the keyboard.
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
            (None, true) => {
                if let Some(back) = self.edit_return.take() {
                    back.focus(window, cx);
                }
            }
            _ => {}
        }
        wording.map(|wording| self.draw_edit_question(wording, cx))
    }

    fn draw_edit_question(&self, wording: Wording, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let (dismiss_label, dismiss) = wording.dismiss;
        let last: Button = (
            "dialog-cancel",
            dismiss_label,
            ButtonKind::Secondary,
            dismiss,
        );
        let buttons: Vec<ActionButton> = wording
            .buttons
            .into_iter()
            .chain([last])
            .map(|(id, label, kind, answer)| {
                ActionButton::new(id, label, kind).on_click(
                    cx.listener(move |this, _, window, cx| this.answer_edit(answer, window, cx)),
                )
            })
            .collect();
        let view = cx.entity();
        let dialog = Dialog::new(wording.title, &self.edit_focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer_edit(dismiss, window, cx));
        });
        let link = wording.differences.map(|id| {
            let show = cx.listener(move |this, _, window, cx| {
                this.answer_edit(Answer::Differences(id), window, cx);
            });
            // Left, where the text begins, not across the whole card.
            div().flex().child(Link::new(
                "dialog-differences",
                strings::SHOW_DIFFERENCES,
                show,
            ))
        });
        let dialog = wording.body.into_iter().fold(dialog, |dialog, text| {
            dialog.child(div().text_color(muted).child(text))
        });
        link.into_iter()
            .fold(dialog, Dialog::child)
            .buttons(buttons)
            .into_any_element()
    }

    fn answer_edit(&mut self, answer: Answer, window: &mut Window, cx: &mut Context<Self>) {
        let edits = self.edits.clone();
        match answer {
            Answer::KeepBoth(id) => edits.update(cx, |edits, cx| edits.keep_both(id, cx)),
            Answer::Overwrite(id) => edits.update(cx, |edits, cx| edits.overwrite(id, cx)),
            Answer::WriteDirectly(id) => {
                edits.update(cx, |edits, cx| edits.write_directly(id, cx));
            }
            Answer::Hold(id) => edits.update(cx, |edits, cx| edits.hold(id, cx)),
            Answer::Finish(end) => edits.update(cx, |edits, cx| edits.answer_finish(end, cx)),
            Answer::Resume(id) => {
                if let Some(server) = edits.update(cx, |edits, cx| edits.resume(id, cx)) {
                    self.connect(server, false, window, cx);
                    // A tab that is already connected will not say so again.
                    let sessions: Vec<_> = self
                        .tabs
                        .list
                        .iter()
                        .map(|tab| tab.session.clone())
                        .collect();
                    for session in sessions {
                        self.attach_edits(&session, cx);
                    }
                }
            }
            Answer::Discard(id) => edits.update(cx, |edits, cx| edits.discard(id, cx)),
            Answer::Later(id) => edits.update(cx, |edits, cx| edits.later(id, cx)),
            Answer::Differences(id) => {
                if let Some(versions) = edits.read(cx).conflict_versions(id) {
                    self.show_differences(&versions, Opener::Files, cx);
                }
            }
        }
        cx.notify();
    }
}

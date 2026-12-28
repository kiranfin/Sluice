//! The questions about files in the editor. They lie above the window whatever tab is on
//! screen, because a save can happen while the user looks elsewhere.

mod wording;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};

use self::wording::{
    Answer, Button, Wording, conflict, direct, finish, leftover, leftover_local, root,
};
use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, Link},
    model::{EditQuestion, EditState},
    strings, theme,
    views::diff::Opener,
};

/// Room for three buttons side by side.
const WIDE: f32 = 470.;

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
            EditQuestion::Direct(id) => direct(edits.item(id)?, edits.offers_root(id, cx)),
            EditQuestion::Root(id) => {
                let edit = edits.item(id)?;
                let server = self.catalog.read(cx).server(&edit.server);
                let mut wording = root(edit);
                wording.live = server.is_some_and(|server| server.production);
                wording
            }
            EditQuestion::Finish(id) => finish(edits.item(id)?),
            EditQuestion::Leftover(id) => {
                if let Some(edit) = edits.local(id) {
                    return Some(leftover_local(edit));
                }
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
        let dialog = dialog.live(wording.live);
        let dialog = if wording.wide {
            dialog.width(WIDE)
        } else {
            dialog
        };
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
            Answer::UseRoot(id) => edits.update(cx, |edits, cx| edits.use_root(id, cx)),
            Answer::DeclineRoot(id) => edits.update(cx, |edits, cx| edits.decline_root(id, cx)),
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

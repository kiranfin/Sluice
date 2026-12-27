//! The dialog for unpacking: reading the list, then the question, or why it is not done.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, Context, EventEmitter, FocusHandle, FontWeight, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Task, Window, div,
};
use sluice_core::{ArchiveContents, RemotePath, ServerProfile, bare_name, free_name};
use sluice_remote::{ArchiveFailure, Listed, RemoteFs, UnpackJob};

use super::AskEvent;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, mono_box, progress_bar, warning_strip},
    strings, theme,
};

/// Room for the names of the first entries.
const WIDTH: f32 = 470.;
/// The share of the bar while nothing can be counted.
const WAITING: f32 = 0.45;

/// The archive the dialog is about.
pub(super) struct UnpackSubject {
    folder: RemotePath,
    archive: String,
    server: SharedString,
    live: bool,
    /// The names in the folder, which the new folder must not have.
    taken: Vec<String>,
}

impl UnpackSubject {
    pub(super) fn new(
        server: &ServerProfile,
        folder: RemotePath,
        archive: String,
        taken: Vec<String>,
    ) -> Self {
        Self {
            folder,
            archive,
            server: server.name.clone().into(),
            live: server.production,
            taken,
        }
    }
}

/// How far the dialog is.
enum Stage {
    Reading,
    Ready {
        contents: ArchiveContents,
        stamp: String,
        free: Option<u64>,
        /// The name of the new folder.
        target: String,
    },
    Refused {
        reason: String,
        entry: Option<String>,
    },
}

pub(super) struct UnpackView {
    /// `None` for a dialog that only says why an archive was not unpacked.
    subject: Option<UnpackSubject>,
    archive: String,
    stage: Stage,
    focus: FocusHandle,
    _reading: Option<Task<()>>,
}

impl EventEmitter<AskEvent> for UnpackView {}

impl UnpackView {
    /// Starts to read what the archive holds.
    pub(super) fn reading(
        subject: UnpackSubject,
        files: &Arc<dyn RemoteFs>,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        let listing = files.list_archive(subject.folder.clone(), subject.archive.clone());
        let listing = cx.background_executor().spawn(listing);
        let reading = cx.spawn(async move |this, cx| {
            let listed = listing.await;
            let listed = listed.unwrap_or_else(|error| {
                tracing::warn!(%error, "the archive was not listed");
                Listed::Not(ArchiveFailure::Remote(error))
            });
            // The dialog is gone once it is closed; then nobody waits for this.
            this.update(cx, |this, cx| this.listed(listed, cx)).ok();
        });
        Self {
            archive: subject.archive.clone(),
            subject: Some(subject),
            stage: Stage::Reading,
            focus,
            _reading: Some(reading),
        }
    }

    /// Only says why an archive was not unpacked.
    pub(super) fn refused(
        archive: String,
        reason: String,
        entry: Option<String>,
        focus: FocusHandle,
    ) -> Self {
        Self {
            subject: None,
            archive,
            stage: Stage::Refused { reason, entry },
            focus,
            _reading: None,
        }
    }

    fn listed(&mut self, listed: Listed, cx: &mut Context<Self>) {
        let Some(subject) = &self.subject else {
            return;
        };
        self.stage = match listed {
            Listed::Ready {
                contents,
                stamp,
                free,
            } => {
                let taken = |name: &str| subject.taken.iter().any(|one| one == name);
                Stage::Ready {
                    target: free_name(bare_name(&subject.archive), "", taken),
                    contents,
                    stamp,
                    free,
                }
            }
            Listed::Not(failure) => {
                let (reason, entry) = strings::not_unpacked(&failure, &subject.server);
                Stage::Refused { reason, entry }
            }
        };
        cx.notify();
    }

    fn unpack(&mut self, cx: &mut Context<Self>) {
        let (
            Some(subject),
            Stage::Ready {
                contents,
                stamp,
                target,
                ..
            },
        ) = (&self.subject, &self.stage)
        else {
            return;
        };
        cx.emit(AskEvent::Unpack(UnpackJob {
            folder: subject.folder.clone(),
            archive: subject.archive.clone(),
            stamp: stamp.clone(),
            target: target.clone(),
            only_folder: contents.only_folder.clone(),
            entries: contents.entries,
        }));
    }

    fn dialog(&self, title: String, cx: &mut Context<Self>) -> Dialog {
        let view = cx.entity();
        let live = self.subject.as_ref().is_some_and(|subject| subject.live);
        Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(AskEvent::Close));
        })
        .width(WIDTH)
        .live(live)
    }

    fn close_button(
        id: &'static str,
        label: &'static str,
        kind: ButtonKind,
        cx: &mut Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, label, kind)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(AskEvent::Close)))
    }

    fn waiting(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(gpui_kit::px(10.))
            .child(progress_bar(WAITING, cx))
            .child(div().text_color(muted).child(strings::READING_ARCHIVE));
        let cancel = Self::close_button(
            "dialog-cancel",
            strings::CANCEL.get(),
            ButtonKind::Secondary,
            cx,
        );
        let dialog = self.dialog(strings::unpack_title(&self.archive), cx);
        dialog.child(body).buttons([cancel]).into_any_element()
    }

    fn question(
        &self,
        contents: &ArchiveContents,
        free: Option<u64>,
        target: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let short = free.filter(|free| *free < contents.bytes);
        let lead = div()
            .font_weight(FontWeight::MEDIUM)
            .child(strings::archive_holds(contents));
        let into = strings::unpacks_into(target, contents.only_folder.as_deref());
        let (label, kind) = match short {
            Some(_) => (strings::UNPACK_ANYWAY, ButtonKind::Danger),
            None => (strings::UNPACK, ButtonKind::Primary),
        };
        let confirm = ActionButton::new("dialog-confirm", label, kind)
            .on_click(cx.listener(|this, _, _, cx| this.unpack(cx)));
        let cancel = Self::close_button(
            "dialog-cancel",
            strings::CANCEL.get(),
            ButtonKind::Secondary,
            cx,
        );
        let mut dialog = self
            .dialog(strings::unpack_title(&self.archive), cx)
            .child(lead)
            .child(first_names(contents))
            .child(div().text_color(muted).child(into));
        if let Some(free) = short {
            let text = strings::too_little_room(free, contents.bytes);
            dialog = dialog.child(warning_strip(text, None, cx));
        }
        dialog.buttons([confirm, cancel]).into_any_element()
    }

    fn refusal(&self, reason: &str, entry: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let close = Self::close_button(
            "dialog-confirm",
            strings::CLOSE.get(),
            ButtonKind::Primary,
            cx,
        );
        let mut dialog = self
            .dialog(strings::not_unpacked_title(&self.archive), cx)
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(reason.to_owned()),
            );
        if let Some(entry) = entry {
            dialog = dialog.child(mono_box(entry.to_owned(), cx));
        }
        dialog
            .child(div().text_color(muted).child(strings::NOTHING_CHANGED))
            .buttons([close])
            .into_any_element()
    }
}

/// The first entries, one line each, and how many more there are.
fn first_names(contents: &ArchiveContents) -> AnyElement {
    let more = contents.entries.saturating_sub(contents.first.len());
    let rest = (more > 0).then(|| strings::and_more(more));
    let lines = contents.first.iter().cloned().chain(rest);
    div()
        .flex()
        .flex_col()
        .children(lines.map(|line| div().truncate().child(line)))
        .into_any_element()
}

impl Render for UnpackView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.stage {
            Stage::Reading => self.waiting(cx),
            Stage::Ready {
                contents,
                free,
                target,
                ..
            } => self.question(contents, *free, target, cx),
            Stage::Refused { reason, entry } => self.refusal(reason, entry.as_deref(), cx),
        }
    }
}

//! The dialog for packing: the name and kind of the new archive, or why it cannot be made
//! like that.

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable as _, FontWeight,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Subscription, Window, div,
    px,
};
use sluice_core::{
    ArchiveKind, IgnoreRules, RemotePath, ServerProfile, bare_name, fits_one_command, named_as,
};
use sluice_remote::PackJob;

use super::AskEvent;
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Dialog, FieldEvent, FieldState, Segmented, TextField,
        field_state,
    },
    strings, theme,
};

/// Room for a long name.
const WIDTH: f32 = 470.;

/// What is to be packed.
pub(super) struct PackSubject {
    folder: RemotePath,
    names: Vec<String>,
    server: SharedString,
    live: bool,
    /// The names that are left out if the user says so.
    ignored: IgnoreRules,
    /// The names in the folder, which the archive must not have.
    taken: Vec<String>,
}

impl PackSubject {
    pub(super) fn new(
        server: &ServerProfile,
        folder: RemotePath,
        names: Vec<String>,
        taken: Vec<String>,
    ) -> Self {
        Self {
            folder,
            names,
            server: server.name.clone().into(),
            live: server.production,
            ignored: server.ignore.clone(),
            taken,
        }
    }

    /// What the name of the archive starts with: the one entry, else the folder.
    fn wanted_name(&self) -> &str {
        match self.names.as_slice() {
            [one] => bare_name(one),
            _ => bare_name(self.folder.name()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Form,
    /// The names do not fit into one command.
    TooMany,
    /// The server has no `zip`.
    NoZip,
}

pub(super) struct PackView {
    subject: PackSubject,
    stage: Stage,
    kind: ArchiveKind,
    leave_out: bool,
    name: Entity<FieldState>,
    focus: FocusHandle,
    /// The field takes the keyboard when the form is drawn next.
    wants_keyboard: bool,
    _field: Subscription,
}

impl EventEmitter<AskEvent> for PackView {}

impl PackView {
    /// The form, or the word that there are too many names.
    pub(super) fn asking(
        subject: PackSubject,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let stage = if fits_one_command(subject.names.iter().map(String::as_str)) {
            Stage::Form
        } else {
            Stage::TooMany
        };
        Self::new(subject, stage, focus, window, cx)
    }

    /// The word that the server cannot make a zip file, with the way that works.
    pub(super) fn without_zip(
        subject: PackSubject,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new(subject, Stage::NoZip, focus, window, cx)
    }

    fn new(
        subject: PackSubject,
        stage: Stage,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kind = ArchiveKind::TarGz;
        let value = named_as(subject.wanted_name(), kind);
        let name = field_state("", false, window, cx);
        name.update(cx, |field, cx| field.set_value(value, window, cx));
        let field = cx.subscribe(&name, |this, _, event, cx| match event {
            FieldEvent::Change => cx.notify(),
            FieldEvent::PressEnter { .. } => this.pack(cx),
            _ => {}
        });
        Self {
            subject,
            stage,
            kind,
            leave_out: false,
            name,
            focus,
            wants_keyboard: stage == Stage::Form,
            _field: field,
        }
    }

    /// The name of the archive as it would be, or what is wrong with it. An empty field is
    /// wrong without a word.
    fn target(&self, cx: &gpui_kit::App) -> Result<String, Option<&'static str>> {
        let typed = self.name.read(cx).value();
        if typed.trim().is_empty() {
            return Err(None);
        }
        let target = named_as(&typed, self.kind);
        let usable =
            self.subject.folder.join(&target).is_some() && !target.chars().any(char::is_control);
        if !usable {
            return Err(Some(strings::ARCHIVE_NAME_UNUSABLE.get()));
        }
        if self.subject.taken.contains(&target) {
            return Err(Some(strings::ARCHIVE_NAME_TAKEN.get()));
        }
        Ok(target)
    }

    fn pack(&mut self, cx: &mut Context<Self>) {
        let Ok(target) = self.target(cx) else {
            return;
        };
        if self.stage != Stage::Form {
            return;
        }
        let left_out = if self.leave_out {
            self.subject.ignored.clone()
        } else {
            IgnoreRules::parse("")
        };
        cx.emit(AskEvent::Pack(PackJob {
            folder: self.subject.folder.clone(),
            names: self.subject.names.clone(),
            target,
            kind: self.kind,
            left_out,
        }));
    }

    /// Changes the kind, and the ending of the name with it.
    fn pick(&mut self, kind: ArchiveKind, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.name.read(cx).value();
        let value = named_as(bare_name(&typed), kind);
        self.kind = kind;
        self.name
            .update(cx, |field, cx| field.set_value(value, window, cx));
        cx.notify();
    }

    fn dialog(&self, cx: &mut Context<Self>) -> Dialog {
        let view = cx.entity();
        let title = strings::pack_title(&self.subject.names);
        Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |_, cx| cx.emit(AskEvent::Close));
        })
        .width(WIDTH)
        .live(self.subject.live)
    }

    fn close_button(label: &'static str, cx: &mut Context<Self>) -> ActionButton {
        ActionButton::new("dialog-cancel", label, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(AskEvent::Close)))
    }

    /// The kind, and whether the ignored names stay out.
    fn options(&self, cx: &mut Context<Self>) -> [Option<AnyElement>; 2] {
        let view = cx.entity();
        let kinds = [
            (ArchiveKind::TarGz, ArchiveKind::TarGz.ending()),
            (ArchiveKind::Zip, ArchiveKind::Zip.ending()),
        ];
        let kind = Segmented::new("pack-kind", &kinds, self.kind, move |kind, window, cx| {
            view.update(cx, |this, cx| this.pick(kind, window, cx));
        });
        let ignored = self.subject.ignored.to_text();
        let leave_out = (!ignored.is_empty()).then(|| {
            let label = strings::leave_out_ignored(&ignored);
            let toggle = cx.listener(|this: &mut Self, _, _, cx| {
                this.leave_out = !this.leave_out;
                cx.notify();
            });
            CheckRow::new("pack-ignored", label, self.leave_out, toggle).into_any_element()
        });
        [Some(div().flex().child(kind).into_any_element()), leave_out]
    }

    fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let bad = theme::current(cx).colors.bad;
        let target = self.target(cx);
        let field =
            TextField::new("pack-name", strings::ARCHIVE_NAME, &self.name).wrong(target.is_err());
        let wrong = target.as_ref().err().copied().flatten();
        let confirm = ActionButton::new("dialog-confirm", strings::PACK, ButtonKind::Primary)
            .enabled(target.is_ok())
            .on_click(cx.listener(|this, _, _, cx| this.pack(cx)));
        let cancel = Self::close_button(strings::CANCEL.get(), cx);
        let mut dialog = self.dialog(cx).child(field);
        if let Some(wrong) = wrong {
            dialog = dialog.child(div().text_color(bad).child(wrong));
        }
        for option in self.options(cx).into_iter().flatten() {
            dialog = dialog.child(option);
        }
        dialog.buttons([confirm, cancel]).into_any_element()
    }

    /// Two sentences, the first one the point.
    fn words(lead: String, rest: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().font_weight(FontWeight::MEDIUM).child(lead))
            .child(div().text_color(muted).child(rest))
            .into_any_element()
    }

    fn too_many(&self, cx: &mut Context<Self>) -> AnyElement {
        let lead = strings::TOO_MANY_NAMES.into();
        let words = Self::words(lead, strings::PACK_THE_FOLDER.get(), cx);
        let close = Self::close_button(strings::CLOSE.get(), cx);
        let dialog = self.dialog(cx).child(words);
        dialog.buttons([close]).into_any_element()
    }

    fn no_zip(&self, cx: &mut Context<Self>) -> AnyElement {
        let lead = strings::missing_program(&self.subject.server, "zip");
        let words = Self::words(lead, strings::TAR_WORKS.get(), cx);
        let back = ActionButton::new("dialog-confirm", strings::PACK_AS_TAR, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage = Stage::Form;
                this.wants_keyboard = true;
                cx.notify();
            }));
        let cancel = Self::close_button(strings::CANCEL.get(), cx);
        let dialog = self.dialog(cx).child(words);
        dialog.buttons([back, cancel]).into_any_element()
    }
}

impl Render for PackView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.wants_keyboard) {
            let field = self.name.read(cx).focus_handle(cx);
            // After the dialog has taken the keyboard, and once the field is there.
            window.defer(cx, move |window, cx| field.focus(window, cx));
        }
        match self.stage {
            Stage::Form => self.form(cx),
            Stage::TooMany => self.too_many(cx),
            Stage::NoZip => self.no_zip(cx),
        }
    }
}

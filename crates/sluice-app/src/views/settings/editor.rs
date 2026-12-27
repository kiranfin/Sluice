//! The page that says where and with which program server files are edited.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, PathPromptOptions, Styled as _, div,
    px,
};
use sluice_core::EditWith;

use super::{SettingsDialog, pages::Choices};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, form_row, path_box},
    strings, theme,
};

impl SettingsDialog {
    pub(super) fn editor(&self, choices: &Choices, cx: &mut Context<Self>) -> AnyElement {
        let with = self.catalog.read(cx).settings().edit_with;
        let size = choices
            .editor_size
            .element("choice-editor-size", strings::EDITOR_SIZE);
        let page = div().flex().flex_col().gap(px(10.)).child(form_row(
            strings::EDIT_WITH,
            choices
                .edit_with
                .element("choice-edit-with", strings::EDIT_WITH),
        ));
        match with {
            EditWith::BuiltIn => page
                .child(form_row(strings::EDITOR_SIZE, size))
                .child(self.wrap_row(cx))
                .child(note(strings::EDIT_WITH_SLUICE_NOTE.get(), cx)),
            EditWith::External => page.children(self.program(cx)),
        }
        .into_any_element()
    }

    fn wrap_row(&self, cx: &mut Context<Self>) -> CheckRow {
        let on = self.catalog.read(cx).settings().editor_wrap;
        let flip = cx.listener(move |this: &mut Self, _, _, cx| {
            this.change(move |settings| settings.editor_wrap = !on, cx);
        });
        CheckRow::new("editor-wrap-lines", strings::EDITOR_WRAP, on, flip)
    }

    /// The rows about the other program.
    fn program(&self, cx: &mut Context<Self>) -> [AnyElement; 3] {
        let chosen = self.catalog.read(cx).settings().editor.clone();
        let shown = chosen.as_ref().map(|path| path.display().to_string());
        let browse = ActionButton::new("editor-browse", strings::BROWSE, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| Self::pick_editor(cx)));
        let reset = chosen.is_some().then(|| {
            ActionButton::new("editor-reset", strings::EDITOR_RESET, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.change(|settings| settings.editor = None, cx);
                }))
        });
        // Below the path, which needs the whole width to be readable.
        let buttons = div()
            .flex()
            .justify_end()
            .gap(px(6.))
            .child(browse)
            .children(reset);
        let path = div()
            .flex()
            .child(path_box(shown, strings::EDITOR_DEFAULT.get(), cx));
        [
            form_row(strings::EDITOR_PROGRAM, path),
            buttons.into_any_element(),
            note(strings::EDITOR_NOTE.get(), cx),
        ]
    }

    fn pick_editor(cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelling the dialog is not an error.
            let Ok(Ok(Some(mut paths))) = picked.await else {
                return;
            };
            let Some(path): Option<PathBuf> = paths.pop() else {
                return;
            };
            this.update(cx, |this, cx| {
                this.change(|settings| settings.editor = Some(path.clone()), cx);
            })
            .ok();
        })
        .detach();
    }
}

fn note(text: &'static str, cx: &Context<SettingsDialog>) -> AnyElement {
    div()
        .text_color(theme::current(cx).colors.muted)
        .child(text)
        .into_any_element()
}

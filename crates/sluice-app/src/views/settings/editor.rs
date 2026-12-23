//! The page that says which program files are edited with.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, PathPromptOptions, Styled as _, div,
    px,
};

use super::SettingsDialog;
use crate::{
    components::{ActionButton, ButtonKind, form_row, path_box},
    strings, theme,
};

impl SettingsDialog {
    pub(super) fn editor(&self, cx: &mut Context<Self>) -> AnyElement {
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
            .child(path_box(shown, strings::EDITOR_DEFAULT, cx));
        let note = div()
            .text_color(theme::current(cx).colors.muted)
            .child(strings::EDITOR_NOTE);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(form_row(strings::EDITOR_PROGRAM, path))
            .child(buttons)
            .child(note)
            .into_any_element()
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

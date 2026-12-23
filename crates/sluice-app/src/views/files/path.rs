//! Where a column looks: the steps of its path and the ways to another folder.

use gpui_kit::{App, Context, PathPromptOptions, SharedString};

use super::column::ColumnView;
use crate::model::Place;

impl ColumnView {
    pub(super) fn steps(&self, cx: &App) -> Vec<SharedString> {
        match self.model.read(cx).place() {
            Some(Place::Local(folder)) => folder
                .components()
                .filter(|part| part.as_os_str() != r"\")
                .map(|part| part.as_os_str().to_string_lossy().into_owned().into())
                .collect(),
            Some(Place::Remote(folder)) => std::iter::once("/".into())
                .chain(
                    folder
                        .parts()
                        .into_iter()
                        .map(|part| part.to_owned().into()),
                )
                .collect(),
            None => Vec::new(),
        }
    }

    /// Opens the folder that step number `index` of the path bar stands for.
    pub(super) fn jump(&mut self, index: usize, cx: &mut Context<Self>) {
        let place = match self.model.read(cx).place() {
            Some(Place::Local(folder)) => {
                let depth = self.steps(cx).len();
                let up = depth.saturating_sub(index + 1);
                folder
                    .ancestors()
                    .nth(up)
                    .map(|path| Place::Local(path.to_owned()))
            }
            Some(Place::Remote(folder)) => Some(Place::Remote(folder.ancestor(index))),
            None => None,
        };
        if let Some(place) = place {
            self.model
                .update(cx, |column, cx| column.navigate(place, cx));
        }
    }

    /// Asks Windows for another local folder.
    pub(super) fn choose_folder(cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelling the dialog is not an error.
            let Ok(Ok(Some(mut paths))) = picked.await else {
                return;
            };
            let Some(folder) = paths.pop() else { return };
            this.update(cx, |this, cx| {
                this.model.update(cx, |column, cx| {
                    column.navigate(Place::Local(folder), cx);
                });
            })
            .ok();
        })
        .detach();
    }
}

//! Where a column looks: the steps of its path and the ways to another folder.

use std::path::{Path, PathBuf};

use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, PathPromptOptions, SharedString, Styled as _, Subscription, Window, div,
};
use sluice_core::RemotePath;

use super::column::ColumnView;
use crate::{
    components::{FieldEvent, FieldState, field_state, path_bar, path_field},
    model::Place,
};

/// The field a folder is typed into.
pub(super) struct Address {
    pub(super) field: Entity<FieldState>,
    /// The folder on screen when the typing started.
    from: Place,
    _events: Subscription,
}

/// The folder of this PC that `text` names, seen from `from`. Quotes, as the Explorer
/// copies paths with them, and a drive without a backslash are understood.
fn local_folder(from: &Path, text: &str) -> Option<PathBuf> {
    let text = text.trim().trim_matches('"');
    let drive = text.len() == 2 && text.ends_with(':');
    let typed = if drive {
        format!(r"{text}\")
    } else {
        text.to_owned()
    };
    let full = std::path::absolute(from.join(typed)).ok()?;
    // Without the separators somebody left at the end.
    Some(full.components().collect())
}

/// The folder `text` names, seen from `from`; a name alone is a folder inside it.
pub(super) fn typed_folder(from: &Place, text: &str) -> Option<Place> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    match from {
        Place::Local(from) => local_folder(from, text).map(Place::Local),
        Place::Remote(_) if text.starts_with('/') => Some(Place::Remote(RemotePath::parse(text))),
        Place::Remote(from) => {
            let below = format!("{}/{text}", from.as_str());
            Some(Place::Remote(RemotePath::parse(&below)))
        }
    }
}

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

    /// The path bar, or the field while a folder is typed.
    pub(super) fn path(&self, cx: &mut Context<Self>) -> AnyElement {
        let id = self.side.id("local-path", "remote-path");
        if let Some(address) = &self.address {
            let view = cx.entity();
            let escape = move |window: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| this.close_path(window, cx));
            };
            return div()
                .flex_1()
                .min_w_0()
                .flex()
                .capture_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        escape(window, cx);
                    }
                })
                .child(path_field(id, &address.field, cx))
                .into_any_element();
        }
        let edit_id = self.side.id("local-path-edit", "remote-path-edit");
        let (jump, edit) = (cx.entity(), cx.entity());
        let steps = self.steps(cx);
        let targets: Vec<_> = (0..steps.len())
            .map(|index| {
                self.step_place(index, cx)
                    .map(|place| self.target(place, cx))
            })
            .collect();
        path_bar(
            (id, edit_id),
            &steps,
            (
                move |index, _: &mut Window, cx: &mut App| {
                    jump.update(cx, |this, cx| this.jump(index, cx));
                },
                move |index: usize| targets.get(index).cloned().flatten(),
            ),
            move |_, window, cx| edit.update(cx, |this, cx| this.edit_path(window, cx)),
            (self.star(cx), self.path_width.clone()),
            cx,
        )
    }

    /// Turns the path bar into a field with the folder on screen, ready to be replaced.
    pub(super) fn edit_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(from) = self.model.read(cx).place().cloned() else {
            return;
        };
        let text = from.text();
        let field = field_state("", false, window, cx);
        field.update(cx, |field, cx| {
            field.set_value(text.clone(), window, cx);
            field.set_selected_range(0..text.len(), cx);
        });
        let events = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            match event {
                FieldEvent::PressEnter { .. } => this.open_typed(window, cx),
                // The field keeps the focus while another program is in front.
                FieldEvent::Blur if !field.focus_handle(cx).is_focused(window) => {
                    this.address = None;
                    cx.notify();
                }
                _ => {}
            }
        });
        let focus = field.focus_handle(cx);
        // After this frame, so that the field is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        self.address = Some(Address {
            field,
            from,
            _events: events,
        });
        cx.notify();
    }

    fn open_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = &self.address else {
            return;
        };
        let text = address.field.read(cx).value();
        let place = match &address.from {
            _ if text.trim().is_empty() => None,
            Place::Local(from) => local_folder(from, &text).map(Place::Local),
            Place::Remote(_) => Some(Place::Remote(RemotePath::parse(text.trim()))),
        };
        self.close_path(window, cx);
        if let Some(place) = place {
            self.model.update(cx, |column, cx| column.go_to(place, cx));
        }
    }

    /// Gives up the typed path and hands the keyboard back to the list.
    pub(super) fn close_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.address.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        }
    }

    /// Whether the folder the typing started in has been left.
    pub(super) fn path_outdated(&self, cx: &App) -> bool {
        let place = self.model.read(cx).place();
        self.address
            .as_ref()
            .is_some_and(|address| place != Some(&address.from))
    }

    /// Opens the folder that step number `index` of the path bar stands for.
    pub(super) fn jump(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(place) = self.step_place(index, cx) {
            self.model.update(cx, |column, cx| column.open(place, cx));
        }
    }

    /// The folder of step number `index`.
    fn step_place(&self, index: usize, cx: &App) -> Option<Place> {
        match self.model.read(cx).place() {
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
                    column.open(Place::Local(folder), cx);
                });
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_folders_are_read_as_windows_writes_them() {
        let from = Path::new(r"C:\Users\du\site");
        let folder = |text| local_folder(from, text).map(|path| path.display().to_string());
        let full = |path: &str| Some(path.to_owned());

        assert_eq!(folder(r" D:\web\ "), full(r"D:\web"));
        assert_eq!(folder(r#""D:\web shop""#), full(r"D:\web shop"));
        assert_eq!(folder("d:"), full(r"d:\"));
        assert_eq!(folder("assets/img"), full(r"C:\Users\du\site\assets\img"));
        assert_eq!(folder(r"..\other"), full(r"C:\Users\du\other"));
    }

    #[test]
    fn a_name_alone_is_a_folder_of_the_server_inside_the_current_one() {
        let from = Place::Remote(RemotePath::parse("/srv/www"));
        let folder = |text| typed_folder(&from, text).map(|place| place.text());

        assert_eq!(folder("img").as_deref(), Some("/srv/www/img"));
        assert_eq!(folder("..").as_deref(), Some("/srv"));
        assert_eq!(folder(" /var ").as_deref(), Some("/var"));
        assert_eq!(folder("  "), None);
    }
}

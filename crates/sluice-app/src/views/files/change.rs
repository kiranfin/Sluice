//! Deleting, renaming and creating folders.

use std::{fs, path::Path, rc::Rc};

use gpui_kit::{Context, SharedString};
use sluice_core::Entry;

use super::{Files, Question, side::Side};
use crate::{model::Place, strings};

/// Renames on this PC without ever replacing another file.
fn rename_local(from: &Path, to: &Path, only_case: bool) -> Result<(), String> {
    if !only_case && to.exists() {
        return Err(strings::NAME_TAKEN.into());
    }
    fs::rename(from, to).map_err(|error| local_refused(&error))
}

/// What to say when something on this PC could not be changed.
pub(super) fn local_refused(error: &std::io::Error) -> String {
    tracing::warn!(%error, "a change on this PC failed");
    strings::local_reason(error).into()
}

impl Files {
    /// The column with a selection, its folder and the selected entries.
    pub(super) fn selection(&self, cx: &gpui_kit::App) -> Option<(Side, Place, Rc<Vec<Entry>>)> {
        self.visible_sides(cx).iter().find_map(|&side| {
            let column = self.column(side, cx);
            let column = column.read(cx);
            let entries = column.selection();
            let folder = column.place()?.clone();
            (!entries.is_empty()).then_some((side, folder, entries))
        })
    }

    pub(super) fn ask_delete(&mut self, cx: &mut Context<Self>) {
        if let Some((side, folder, entries)) = self.selection(cx) {
            self.question = Some(Question::Delete {
                side,
                folder,
                entries: entries.to_vec(),
            });
            cx.notify();
        }
    }

    /// Removes entries: on the server for good, on this PC into the recycle bin.
    pub(super) fn delete(&mut self, folder: Place, entries: Vec<Entry>, cx: &mut Context<Self>) {
        let side = Side::of(&folder);
        match folder {
            Place::Local(folder) => {
                let bin = self.services.bin.clone();
                let work = async move {
                    for entry in entries {
                        bin.discard(&folder.join(&entry.name)).map_err(|error| {
                            tracing::warn!(%error, "moving to the recycle bin failed");
                            strings::change_failed(&entry.name, strings::NOT_DISCARDED.get())
                        })?;
                    }
                    Ok(())
                };
                self.change(Some(strings::DELETING.get()), side, work, |_, _| {}, cx);
            }
            Place::Remote(folder) => {
                let Some((_, files)) = self.connection(cx) else {
                    return;
                };
                let work = async move {
                    for entry in entries {
                        let Some(path) = folder.join(&entry.name) else {
                            continue;
                        };
                        files.delete(path).await.map_err(|error| {
                            tracing::warn!(%error, "deleting failed");
                            let reason = strings::remote_error(&error);
                            strings::change_failed(&entry.name, &reason)
                        })?;
                    }
                    Ok(())
                };
                self.change(Some(strings::DELETING.get()), side, work, |_, _| {}, cx);
            }
        }
    }

    /// Gives the entry `from` of `folder` the name `to`, which the row has checked.
    pub(super) fn rename(&mut self, folder: Place, from: String, to: &str, cx: &mut Context<Self>) {
        let side = Side::of(&folder);
        match folder {
            Place::Local(folder) => {
                let only_case = to.to_lowercase() == from.to_lowercase();
                let (old, new) = (folder.join(&from), folder.join(to));
                let (before, after) = (from.clone(), to.to_owned());
                let moved = (old.clone(), new.clone());
                // What is open in the editor goes to the new name from now on.
                let follow = move |this: &mut Self, cx: &mut Context<Self>| {
                    this.edits.update(cx, |edits, cx| {
                        edits.local_renamed(&moved.0, &moved.1, cx);
                    });
                    this.column(side, cx)
                        .update(cx, |column, cx| column.renamed(&before, &after, cx));
                };
                let work = async move {
                    rename_local(&old, &new, only_case)
                        .map_err(|reason| strings::change_failed(&from, &reason))
                };
                self.change(None, side, work, follow, cx);
            }
            Place::Remote(folder) => {
                let (Some((server, files)), Some(old), Some(new)) =
                    (self.connection(cx), folder.join(&from), folder.join(to))
                else {
                    return;
                };
                let moved = (old.clone(), new.clone());
                let (before, after) = (from.clone(), to.to_owned());
                // What is open in the editor goes to the new name from now on.
                let follow = move |this: &mut Self, cx: &mut Context<Self>| {
                    this.edits.update(cx, |edits, cx| {
                        edits.renamed(&server.id, &moved.0, &moved.1, cx);
                    });
                    this.column(side, cx)
                        .update(cx, |column, cx| column.renamed(&before, &after, cx));
                };
                let work = async move {
                    files.rename(old, new).await.map_err(|error| {
                        tracing::warn!(%error, "renaming failed");
                        strings::change_failed(&from, &strings::remote_error(&error))
                    })
                };
                self.change(None, side, work, follow, cx);
            }
        }
    }

    /// Creates the folder `name` in `folder`.
    pub(super) fn create(&mut self, folder: Place, name: String, cx: &mut Context<Self>) {
        let side = Side::of(&folder);
        match folder {
            Place::Local(folder) => {
                let new = folder.join(&name);
                let work = async move {
                    fs::create_dir_all(new)
                        .map_err(|error| strings::change_failed(&name, &local_refused(&error)))
                };
                self.change(None, side, work, |_, _| {}, cx);
            }
            Place::Remote(folder) => {
                let (Some((_, files)), Some(new)) = (self.connection(cx), folder.join(&name))
                else {
                    return;
                };
                let work = async move {
                    files.make_folder(new).await.map_err(|error| {
                        tracing::warn!(%error, "creating a folder failed");
                        strings::change_failed(&name, &strings::remote_error(&error))
                    })
                };
                self.change(None, side, work, |_, _| {}, cx);
            }
        }
    }

    /// Runs a change in the background, then reads the folder again; `then` follows one that
    /// worked. The error is the text for the user.
    fn change(
        &mut self,
        busy: Option<&'static str>,
        side: Side,
        work: impl Future<Output = Result<(), String>> + Send + 'static,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.busy = busy;
        self.note = None;
        let on_server = side == Side::Remote;
        self.changing += usize::from(on_server);
        let attempt = self.session.read(cx).attempt();
        let work = cx.background_executor().spawn(work);
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.changing -= usize::from(on_server);
                // The server has changed whatever the tab shows by now.
                if result.is_ok() {
                    then(this, cx);
                }
                if attempt != this.session.read(cx).attempt() {
                    return;
                }
                this.busy = None;
                this.note = result.err().map(SharedString::from);
                this.column(side, cx)
                    .update(cx, crate::model::Column::refresh);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

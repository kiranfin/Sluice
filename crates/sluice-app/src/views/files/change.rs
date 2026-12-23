//! Deleting, renaming and creating folders.

use std::{fs, path::Path};

use gpui_kit::{Context, SharedString};
use sluice_core::{Entry, check_name};

use super::{Files, Question, side::Side};
use crate::{model::Place, strings};

/// Why a typed name cannot be used in a folder that holds `entries`.
fn refusal(side: Side, name: &str, entries: &[Entry]) -> Option<&'static str> {
    if let Err(error) = check_name(name) {
        return Some(strings::name_error(error));
    }
    let taken = entries.iter().any(|entry| match side {
        // Windows does not tell upper from lower case.
        Side::Local => entry.name.to_lowercase() == name.to_lowercase(),
        Side::Remote => entry.name == name,
    });
    taken.then_some(strings::NAME_TAKEN)
}

/// Renames on this PC without ever replacing another file.
fn rename_local(from: &Path, to: &Path, only_case: bool) -> Result<(), String> {
    if !only_case && to.exists() {
        return Err(strings::NAME_TAKEN.into());
    }
    fs::rename(from, to).map_err(|error| strings::local_change_error(&error))
}

impl Files {
    /// The column with a selection, its folder and the selected entries.
    pub(super) fn selection(&self, cx: &gpui_kit::App) -> Option<(Side, Place, Vec<Entry>)> {
        [Side::Local, Side::Remote].into_iter().find_map(|side| {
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
                entries,
            });
            cx.notify();
        }
    }

    pub(super) fn ask_rename(&mut self, cx: &mut Context<Self>) {
        let Some((_, folder, entries)) = self.selection(cx) else {
            return;
        };
        if let [entry] = entries.as_slice() {
            self.question = Some(Question::Rename {
                folder,
                from: entry.name.clone(),
                error: None,
            });
            cx.notify();
        }
    }

    pub(super) fn ask_folder(&mut self, side: Side, cx: &mut Context<Self>) {
        if let Some(folder) = self.place(side, cx) {
            self.question = Some(Question::NewFolder {
                folder,
                error: None,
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
                            strings::change_failed(&entry.name, strings::NOT_DISCARDED)
                        })?;
                    }
                    Ok(())
                };
                self.change(Some(strings::DELETING), side, work, cx);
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
                self.change(Some(strings::DELETING), side, work, cx);
            }
        }
    }

    /// Gives the entry `from` the typed name, or keeps the dialog open and says why not.
    pub(super) fn rename(&mut self, folder: Place, from: String, cx: &mut Context<Self>) {
        let side = Side::of(&folder);
        let name = self.name.read(cx).value().trim().to_owned();
        if name == from {
            return cx.notify();
        }
        let only_case = side == Side::Local && name.to_lowercase() == from.to_lowercase();
        let mut others = self.column(side, cx).read(cx).entries().to_vec();
        others.retain(|entry| entry.name != from);
        if let Some(error) = refusal(side, &name, &others) {
            self.question = Some(Question::Rename {
                folder,
                from,
                error: Some(error),
            });
            return cx.notify();
        }
        match folder {
            Place::Local(folder) => {
                let (old, new) = (folder.join(&from), folder.join(&name));
                let work = async move {
                    rename_local(&old, &new, only_case)
                        .map_err(|reason| strings::change_failed(&from, &reason))
                };
                self.change(None, side, work, cx);
            }
            Place::Remote(folder) => {
                let (Some((_, files)), Some(old), Some(new)) =
                    (self.connection(cx), folder.join(&from), folder.join(&name))
                else {
                    return;
                };
                let work = async move {
                    files.rename(old, new).await.map_err(|error| {
                        tracing::warn!(%error, "renaming failed");
                        strings::change_failed(&from, &strings::remote_error(&error))
                    })
                };
                self.change(None, side, work, cx);
            }
        }
    }

    /// Creates the typed folder, or keeps the dialog open and says why not.
    pub(super) fn create(&mut self, folder: Place, cx: &mut Context<Self>) {
        let side = Side::of(&folder);
        let name = self.name.read(cx).value().trim().to_owned();
        let entries = self.column(side, cx).read(cx).entries().to_vec();
        if let Some(error) = refusal(side, &name, &entries) {
            self.question = Some(Question::NewFolder {
                folder,
                error: Some(error),
            });
            return cx.notify();
        }
        match folder {
            Place::Local(folder) => {
                let new = folder.join(&name);
                let work = async move {
                    fs::create_dir_all(new).map_err(|error| {
                        strings::change_failed(&name, &strings::local_change_error(&error))
                    })
                };
                self.change(None, side, work, cx);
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
                self.change(None, side, work, cx);
            }
        }
    }

    /// Runs a change in the background, then reads the folder again. The error is the text
    /// for the user.
    fn change(
        &mut self,
        busy: Option<&'static str>,
        side: Side,
        work: impl Future<Output = Result<(), String>> + Send + 'static,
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

#[cfg(test)]
mod tests {
    use sluice_core::NameError;

    use super::*;

    #[test]
    fn a_taken_name_is_refused_as_each_side_reads_it() {
        let entries = [Entry::file("Index.html", 1, None)];
        assert_eq!(
            refusal(Side::Local, "index.html", &entries),
            Some(strings::NAME_TAKEN)
        );
        assert_eq!(refusal(Side::Remote, "index.html", &entries), None);
        assert_eq!(
            refusal(Side::Remote, "", &entries),
            Some(strings::name_error(NameError::Empty))
        );
    }
}

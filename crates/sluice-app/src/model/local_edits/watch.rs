//! Looking at the open files of this PC every second, to notice what other programs do.

use std::time::{Duration, UNIX_EPOCH};

use gpui_kit::Context;
use sluice_core::{Content, FileState, Probe, Stamp};

use super::{
    super::edits::{Edits, Page},
    LocalEdit, Outside,
    disk::{self, Found},
    item::Standing,
    page_of,
};
use crate::{
    format,
    model::{Origin, Version, Versions},
    strings,
};

/// How often the files are looked at.
const LOOK: Duration = Duration::from_secs(1);

/// Whether this file is worth a look right now.
fn watched(edit: &LocalEdit) -> bool {
    let read = matches!(edit.page, Some(Page::Text(_) | Page::NotText));
    read && edit.standing == Standing::Open
}

impl Edits {
    /// Starts watching, unless it already runs.
    pub(super) fn watch_local(&mut self, cx: &mut Context<Self>) {
        if self.watching_local {
            return;
        }
        self.watching_local = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                let watching = this.update(cx, |this, cx| {
                    this.look_at_local(cx);
                    this.watching_local = this.local.iter().any(watched);
                    this.watching_local
                });
                if !matches!(watching, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Each file is looked at on its own, so that one on a slow drive holds up no other.
    fn look_at_local(&mut self, cx: &mut Context<Self>) {
        let due = self
            .local
            .iter_mut()
            .filter(|edit| watched(edit) && !edit.looking && !edit.writing);
        for edit in due {
            edit.looking = true;
            let (id, path, seen, before) = (edit.id, edit.path.clone(), edit.seen, edit.looked);
            let outside = match edit.outside {
                Some(Outside::Changed(_, state)) => Some(state),
                _ => None,
            };
            let look = cx
                .background_executor()
                .spawn(async move { disk::look(&path, [seen, outside], before) });
            cx.spawn(async move |this, cx| {
                let found = look.await;
                // The edits are gone when the window closes; then nobody waits for this.
                this.update(cx, |this, cx| this.looked(id, seen, found, cx))
                    .ok();
            })
            .detach();
        }
    }

    fn looked(&mut self, id: u64, seen: Option<FileState>, found: Found, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        edit.looking = false;
        // A save in between makes the look old.
        if edit.writing || edit.seen != seen {
            return;
        }
        let settled = edit.looked == Some(found.probe);
        edit.looked = Some(found.probe);
        match found.probe {
            Probe::Gone if settled && !matches!(edit.outside, Some(Outside::Gone)) => {
                edit.outside = Some(Outside::Gone);
                edit.said = None;
            }
            // It came back as it was.
            Probe::There(state) if Some(state) == seen && edit.outside.is_some() => {
                edit.outside = None;
            }
            _ => {
                let Some((content, state)) = found.content else {
                    return;
                };
                // Only touched, or written back as it was.
                let same = matches!((&content, &edit.page),
                    (Content::Text(file), Some(Page::Text(shown))) if **shown == *file);
                if same {
                    edit.seen = Some(state);
                    edit.outside = None;
                } else {
                    edit.outside = Some(Outside::Changed(content, state));
                }
            }
        }
        cx.notify();
    }

    /// Takes what another program left in the file, for a text without changes of its own or
    /// because the user wants it.
    pub fn take_outside(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(edit) = self.local_mut(id) else {
            return;
        };
        let Some(Outside::Changed(content, state)) = edit.outside.take() else {
            return;
        };
        edit.workspace.drop_draft();
        edit.page = Some(page_of(content));
        edit.seen = Some(state);
        edit.failed = None;
        edit.version += 1;
        edit.said = Some(strings::RELOADED.into());
        edit.save_record();
        cx.notify();
    }

    /// What another program left in the file against the text in the editor, which is
    /// written aside in the encoding of the file.
    pub fn compare_local(&self, id: u64, text: &str) -> Option<Versions> {
        let edit = self.local(id)?;
        let (Some(Page::Text(file)), Some(Outside::Changed(_, state))) =
            (&edit.page, &edit.outside)
        else {
            return None;
        };
        let bytes = file.format.encode(text);
        let bytes = bytes.unwrap_or_else(|_| text.as_bytes().to_vec());
        if let Err(error) = edit.workspace.write(edit.name(), &bytes) {
            tracing::warn!(%error, "the text cannot be compared");
            return None;
        }
        let version = |title: &str, size, modified, source| Version {
            title: title.to_owned().into(),
            stamp: Some(Stamp { size, modified }),
            source: Origin::Local(source),
        };
        let written = state.modified.duration_since(UNIX_EPOCH).ok();
        let written = written.and_then(|since| i64::try_from(since.as_secs()).ok());
        Some(Versions {
            name: edit.name().to_owned(),
            place: format::local_path(edit.folder()).into(),
            old: version(
                strings::YOUR_VERSION.get(),
                bytes.len() as u64,
                None,
                edit.workspace.path(edit.name()),
            ),
            new: version(
                strings::THIS_PC.get(),
                state.size,
                written,
                edit.path.clone(),
            ),
        })
    }
}

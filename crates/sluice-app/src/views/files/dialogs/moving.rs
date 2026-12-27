//! The questions about moving: into which folder, and on a live server whether to at all.

use std::{path::Path, sync::Arc};

use gpui_kit::{Context, Entity, Window};
use sluice_core::{Entry, EntryKind};
use sluice_remote::RemoteFs;

use super::{Files, Question, wording::Wording, wording::shortened};
use crate::{
    components::{ButtonKind, FieldEvent, FieldState, field_state},
    model::Place,
    strings,
    views::files::{moving::Move, path::typed_folder},
};

impl Files {
    /// Asks for the folder to move the selection into, which needs no mouse.
    pub(in crate::views::files) fn ask_move_to(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((_, from, entries)) = self.selection(cx) else {
            return;
        };
        let field = field_state("", false, window, cx);
        let text = from.text();
        field.update(cx, |field, cx| {
            field.set_value(text.clone(), window, cx);
            field.set_selected_range(0..text.len(), cx);
        });
        let enter = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, FieldEvent::PressEnter { .. }) {
                this.confirm(cx);
            }
        });
        self.question = Some(Question::MoveTo {
            from,
            entries: entries.to_vec(),
            field,
            _enter: enter,
        });
        cx.notify();
    }

    /// Moves into the typed folder once it is known to be there.
    pub(super) fn move_typed(
        &mut self,
        (from, entries): (Place, Vec<Entry>),
        text: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(into) = typed_folder(&from, text) else {
            return;
        };
        let attempt = self.session.read(cx).attempt();
        let server = self.connection(cx).map(|(_, files)| files);
        let there = cx
            .background_executor()
            .spawn(is_folder(into.clone(), server));
        cx.spawn(async move |this, cx| {
            let there = there.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                if attempt != this.session.read(cx).attempt() {
                    return;
                }
                if there {
                    let wanted = Move {
                        from,
                        into,
                        entries,
                    };
                    this.ask_move(wanted, cx);
                } else {
                    this.question = Some(Question::Notice {
                        title: strings::NO_SUCH_FOLDER.into(),
                        body: strings::folder_not_found(&into.text()).into(),
                        names: Vec::new(),
                    });
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

/// Whether there is a folder to move into.
async fn is_folder(place: Place, server: Option<Arc<dyn RemoteFs>>) -> bool {
    match (place, server) {
        (Place::Local(folder), _) => Path::is_dir(&folder),
        (Place::Remote(folder), Some(files)) => files.list(folder).await.is_ok(),
        (Place::Remote(_), None) => false,
    }
}

fn named(entries: &[Entry]) -> (Vec<String>, bool) {
    let names = entries.iter().map(|entry| entry.name.clone()).collect();
    let only_files = entries.iter().all(|entry| entry.kind == EntryKind::File);
    (names, only_files)
}

/// The question before entries of a live server move.
pub(super) fn live_wording(wanted: &Move, server: &str) -> Wording {
    let (names, only_files) = named(&wanted.entries);
    let title = strings::move_question(&names, only_files, &wanted.into.name());
    let body = format!("{} {}", strings::live_body(server), strings::PATHS_CHANGE);
    Wording {
        direct: Vec::new(),
        title: title.into(),
        body: body.into(),
        // One entry is named by the title already.
        names: shortened(&names)
            .into_iter()
            .filter(|_| names.len() > 1)
            .collect(),
        field: None,
        confirm: (strings::MOVE_CONFIRM.get(), ButtonKind::Danger),
        cancel: true,
        live: true,
    }
}

/// The question for the folder to move into.
pub(super) fn target_wording(entries: &[Entry], field: &Entity<FieldState>) -> Wording {
    let (names, only_files) = named(entries);
    Wording {
        direct: Vec::new(),
        title: strings::move_title(&names, only_files).into(),
        body: strings::TARGET_HINT.into(),
        names: Vec::new(),
        field: Some(field.clone()),
        confirm: (strings::MOVE_CONFIRM.get(), ButtonKind::Primary),
        cancel: true,
        live: false,
    }
}

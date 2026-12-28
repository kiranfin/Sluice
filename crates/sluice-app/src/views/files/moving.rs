//! Moving entries from one folder into another of the same side. Nothing is ever replaced.

mod carry;

use gpui_kit::{Context, SharedString};
use sluice_core::{Entry, EntryKind, ServerId};

use super::{Files, Question, side::Side};
use crate::{model::Place, strings};
pub(super) use carry::{Move, into_itself};
use carry::{Mover, Report, carry_out};

/// Whether a move is wanted for itself or takes one back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Purpose {
    Move,
    Undo,
}

impl Files {
    /// Moves, after a question where a mistake would be costly.
    pub(super) fn ask_move(&mut self, wanted: Move, cx: &mut Context<Self>) {
        if wanted.from == wanted.into {
            return;
        }
        if into_itself(&wanted.from, &wanted.entries, &wanted.into) {
            self.note = Some(strings::INTO_ITSELF.into());
        } else if self.busy.is_some() {
            self.note = Some(strings::STILL_BUSY.into());
        } else if Side::of(&wanted.from) == Side::Remote
            && self
                .connection(cx)
                .is_some_and(|(server, _)| server.production)
        {
            self.question = Some(Question::Move(wanted));
        } else {
            self.start_move(wanted, Purpose::Move, cx);
        }
        cx.notify();
    }

    pub(super) fn start_move(&mut self, wanted: Move, purpose: Purpose, cx: &mut Context<Self>) {
        let side = Side::of(&wanted.from);
        let (mover, server) = match side {
            Side::Local => (Mover::Local, None),
            Side::Remote => {
                let Some((server, files)) = self.connection(cx) else {
                    return;
                };
                (Mover::Remote(files), Some(server.id))
            }
        };
        self.busy = Some(strings::MOVING.get());
        self.note = None;
        self.said = None;
        self.changing += usize::from(server.is_some());
        let attempt = self.session.read(cx).attempt();
        let work = cx
            .background_executor()
            .spawn(carry_out(mover, wanted.clone()));
        cx.spawn(async move |this, cx| {
            let report = work.await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| {
                this.changing -= usize::from(server.is_some());
                // The files are elsewhere whatever the tab shows by now.
                this.follow_moved(&wanted, &report.moved, server.as_ref(), cx);
                let same = attempt == this.session.read(cx).attempt();
                this.after_move(&wanted, &report, purpose, same, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// What is open in the editor goes to the new place from now on.
    fn follow_moved(
        &self,
        wanted: &Move,
        moved: &[Entry],
        server: Option<&ServerId>,
        cx: &mut Context<Self>,
    ) {
        for entry in moved {
            let places = (
                wanted.from.child(&entry.name),
                wanted.into.child(&entry.name),
            );
            match places {
                (Some(Place::Local(old)), Some(Place::Local(new))) => {
                    self.edits.update(cx, |edits, cx| {
                        edits.local_renamed(&old, &new, cx);
                    });
                }
                (Some(Place::Remote(old)), Some(Place::Remote(new))) => {
                    if let Some(server) = server {
                        self.edits.update(cx, |edits, cx| {
                            edits.renamed(server, &old, &new, cx);
                        });
                    }
                }
                _ => {}
            }
        }
    }

    /// Says what happened and reads the folder again. Without the connection of the start
    /// there is nothing to take back.
    fn after_move(
        &mut self,
        wanted: &Move,
        report: &Report,
        purpose: Purpose,
        same: bool,
        cx: &mut Context<Self>,
    ) {
        let folder = wanted.into.name();
        // Also after a lost connection: what was moved must be known.
        self.note = report.trouble(&folder).map(SharedString::from);
        if same {
            self.busy = None;
            let side = Side::of(&wanted.from);
            self.column(side, cx)
                .update(cx, crate::model::Column::refresh);
            if report.offline {
                // Neither this move nor an earlier one can be taken back right now.
                self.forget_server_undo();
            } else if !report.moved.is_empty() {
                self.say_moved(wanted, &report.moved, purpose, cx);
            }
        }
        cx.notify();
    }

    fn say_moved(
        &mut self,
        wanted: &Move,
        moved: &[Entry],
        purpose: Purpose,
        cx: &mut Context<Self>,
    ) {
        if purpose == Purpose::Undo {
            return self.say(strings::MOVED_BACK, None, cx);
        }
        let names: Vec<String> = moved.iter().map(|entry| entry.name.clone()).collect();
        let only_files = moved.iter().all(|entry| entry.kind == EntryKind::File);
        let text = strings::moved(&names, only_files, &wanted.into.name());
        self.say_undoable(text, wanted.back(moved.to_vec()), cx);
    }
}

//! Unpacking and packing what is picked on the server: asking first, starting the job and
//! saying how it went.

mod pack;
mod unpack;

use std::{rc::Rc, sync::Arc};

use gpui_kit::{AnyView, App, AppContext as _, Context, Entity, Subscription, Window};
use sluice_core::{ArchiveKind, Entry, EntryKind, RemotePath, ServerProfile};
use sluice_remote::{ArchiveEvent, ArchiveFailure, PackJob, RemoteFs, UnpackJob};

use self::{
    pack::{PackSubject, PackView},
    unpack::{UnpackSubject, UnpackView},
};
use super::{Files, side::Side};
use crate::{
    model::{ArchiveEnded, ArchiveTask, ArchiveWork, Archives, Place},
    strings,
};

/// The dialog on screen.
pub(super) struct ArchiveAsk {
    pub(super) view: AnyView,
    _events: Subscription,
}

/// What a dialog asks of the file view.
pub(super) enum AskEvent {
    Unpack(UnpackJob),
    Pack(PackJob),
    Close,
}

impl Files {
    /// The server folder and the names picked in it, if the server can run programs.
    pub(super) fn picked_on_server(&self, cx: &App) -> Option<(RemotePath, Rc<Vec<Entry>>)> {
        if !self.speaks_sftp(cx) {
            return None;
        }
        match self.selection(cx)? {
            (Side::Remote, Place::Remote(folder), entries) => Some((folder, entries)),
            _ => None,
        }
    }

    /// The one picked server file, if it is an archive.
    pub(super) fn unpackable(&self, cx: &App) -> Option<(RemotePath, String)> {
        let (folder, entries) = self.picked_on_server(cx)?;
        match entries.as_slice() {
            [one] if one.kind == EntryKind::File && ArchiveKind::of(&one.name).is_some() => {
                Some((folder, one.name.clone()))
            }
            _ => None,
        }
    }

    /// What is picked on the server, to be packed.
    pub(super) fn packable(&self, cx: &App) -> Option<(RemotePath, Vec<String>)> {
        let (folder, entries) = self.picked_on_server(cx)?;
        let names = entries.iter().map(|entry| entry.name.clone()).collect();
        Some((folder, names))
    }

    /// The connection, unless its server has a job already, which is then said.
    fn free_server(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<(ServerProfile, Arc<dyn RemoteFs>)> {
        let (server, files) = self.connection(cx)?;
        let running = self.archives.read(cx).of(&server.id);
        let running = running.map(|run| run.task.what());
        if let Some(running) = running {
            self.say(strings::one_job_at_a_time(&running), None, cx);
            return None;
        }
        Some((server, files))
    }

    /// The names in the server folder on screen, hidden ones included.
    fn taken_names(&self, cx: &App) -> Vec<String> {
        let column = self.column(Side::Remote, cx);
        let entries = column.read(cx).entries();
        entries.iter().map(|entry| entry.name.clone()).collect()
    }

    pub(super) fn ask_unpack(&mut self, cx: &mut Context<Self>) {
        let Some((folder, archive)) = self.unpackable(cx) else {
            return;
        };
        let Some((server, files)) = self.free_server(cx) else {
            return;
        };
        let subject = UnpackSubject::new(&server, folder, archive, self.taken_names(cx));
        let focus = self.dialog_focus.clone();
        let view = cx.new(|cx| UnpackView::reading(subject, &files, focus, cx));
        self.open_ask(&view, cx);
    }

    pub(super) fn ask_pack(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((folder, names)) = self.packable(cx) else {
            return;
        };
        let Some((server, _)) = self.free_server(cx) else {
            return;
        };
        let subject = PackSubject::new(&server, folder, names, self.taken_names(cx));
        let focus = self.dialog_focus.clone();
        let view = cx.new(|cx| PackView::asking(subject, focus, window, cx));
        self.open_ask(&view, cx);
    }

    fn open_ask<V>(&mut self, view: &Entity<V>, cx: &mut Context<Self>)
    where
        V: gpui_kit::Render + gpui_kit::EventEmitter<AskEvent>,
    {
        let events = cx.subscribe(view, |this, _, event, cx| this.answered(event, cx));
        self.archive = Some(ArchiveAsk {
            view: view.clone().into(),
            _events: events,
        });
        self.note = None;
        cx.notify();
    }

    fn answered(&mut self, event: &AskEvent, cx: &mut Context<Self>) {
        self.archive = None;
        match event {
            AskEvent::Unpack(job) => self.start_unpack(job.clone(), cx),
            AskEvent::Pack(job) => self.start_pack(job.clone(), cx),
            AskEvent::Close => {}
        }
        cx.notify();
    }

    fn start_unpack(&mut self, job: UnpackJob, cx: &mut Context<Self>) {
        let Some((server, files)) = self.free_server(cx) else {
            return;
        };
        let task = ArchiveTask {
            server: server.id,
            server_name: server.name.into(),
            folder: job.folder.clone(),
            work: ArchiveWork::Unpack,
            archive: job.archive.clone(),
            makes: job.target.clone(),
            names: Vec::new(),
        };
        let running = files.unpack(job);
        self.archives.update(cx, |archives: &mut Archives, cx| {
            archives.follow(task, running, cx);
        });
    }

    fn start_pack(&mut self, job: PackJob, cx: &mut Context<Self>) {
        let Some((server, files)) = self.free_server(cx) else {
            return;
        };
        let task = ArchiveTask {
            server: server.id,
            server_name: server.name.into(),
            folder: job.folder.clone(),
            work: ArchiveWork::Pack,
            archive: job.target.clone(),
            makes: job.target.clone(),
            names: job.names.clone(),
        };
        let running = files.pack(job);
        self.archives.update(cx, |archives: &mut Archives, cx| {
            archives.follow(task, running, cx);
        });
    }

    /// Says how a job of this server went, and shows what it has made.
    pub(crate) fn archive_ended(
        &mut self,
        ended: &ArchiveEnded,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let task = &ended.task;
        match &ended.end {
            ArchiveEvent::Done => {
                self.show_made(task, cx);
                self.say(strings::made(&task.makes), None, cx);
            }
            ArchiveEvent::Stopped => self.say(strings::ARCHIVE_STOPPED, None, cx),
            ArchiveEvent::Failed(ArchiveFailure::Remote(error)) if error.is_offline() => {
                self.note = Some(strings::end_unknown(task.work, &task.archive).into());
                self.show_made(task, cx);
            }
            ArchiveEvent::Failed(failure) => self.tell_failed(task, failure, window, cx),
            // A job does not end with how far it is.
            ArchiveEvent::Progress { .. } => {}
        }
        cx.notify();
    }

    /// Reads the folder again if it is on screen, and selects the new entry.
    fn show_made(&mut self, task: &ArchiveTask, cx: &mut Context<Self>) {
        let here = self.place(Side::Remote, cx) == Some(Place::Remote(task.folder.clone()));
        let ours = self
            .connection(cx)
            .is_some_and(|(server, _)| server.id == task.server);
        if here && ours {
            let name = task.makes.clone();
            self.column(Side::Remote, cx)
                .update(cx, |column, cx| column.read_and_reveal(name, cx));
            self.activate(Side::Remote, cx);
        }
    }

    /// A refusal gets a dialog, unless one is open already; the rest a line above the lists.
    fn tell_failed(
        &mut self,
        task: &ArchiveTask,
        failure: &ArchiveFailure,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.has_question() {
            match (task.work, failure) {
                (ArchiveWork::Unpack, _) => return self.tell_not_unpacked(task, failure, cx),
                (ArchiveWork::Pack, ArchiveFailure::Missing(program)) if program == "zip" => {
                    return self.offer_tar(task, window, cx);
                }
                (ArchiveWork::Pack, _) => {}
            }
        }
        self.note = Some(match task.work {
            ArchiveWork::Unpack => {
                let (reason, _) = strings::not_unpacked(failure, &task.server_name);
                format!("{} {reason}", strings::not_unpacked_title(&task.archive)).into()
            }
            ArchiveWork::Pack => {
                strings::not_packed(&task.archive, failure, &task.server_name).into()
            }
        });
    }

    fn tell_not_unpacked(
        &mut self,
        task: &ArchiveTask,
        failure: &ArchiveFailure,
        cx: &mut Context<Self>,
    ) {
        let focus = self.dialog_focus.clone();
        let (reason, entry) = strings::not_unpacked(failure, &task.server_name);
        let archive = task.archive.clone();
        let view = cx.new(|_| UnpackView::refused(archive, reason, entry, focus));
        self.open_ask(&view, cx);
    }

    /// The server has no `zip`: the same names can still be packed with `tar`.
    fn offer_tar(&mut self, task: &ArchiveTask, window: &mut Window, cx: &mut Context<Self>) {
        let Some((server, _)) = self.connection(cx) else {
            return;
        };
        let taken = self.taken_names(cx);
        let subject = PackSubject::new(&server, task.folder.clone(), task.names.clone(), taken);
        let focus = self.dialog_focus.clone();
        let view = cx.new(|cx| PackView::without_zip(subject, focus, window, cx));
        self.open_ask(&view, cx);
    }
}

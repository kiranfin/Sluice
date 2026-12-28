//! The followed files of all servers. They go on while their tab of the lower area is
//! hidden, and end as soon as they are let go.

use std::{sync::Arc, time::Duration};

use gpui_kit::{AsyncApp, Context, EventEmitter, SharedString, WeakEntity};
use sluice_core::{LogFilter, LogView, RemotePath, ServerId};
use sluice_remote::{
    Execution, ExecutionEvent, ExecutionEvents, Finish, Input, RemoteError, RemoteFs,
};

use super::{RootJob, SudoAsk, SudoProblem};

/// How many files of one server can be followed at once.
const MOST_LOGS: usize = 3;
/// How long new lines gather before they are drawn, so that a busy log leaves the window
/// its time.
const PAUSE: Duration = Duration::from_millis(30);
/// How many pieces are taken at once at most.
const PIECES: usize = 64;

/// How following a file stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogState {
    /// What is added to the file arrives.
    Following,
    /// Nothing more will come.
    Ended(Finish),
    /// It could not be started; the message says why.
    Refused(SharedString),
    /// `sudo` could not go on without the user.
    AwaitsRoot,
}

/// One followed file.
pub struct Log {
    /// Names it among all logs.
    pub id: u64,
    /// The server the file is on.
    pub server: ServerId,
    /// Where the file is.
    pub path: RemotePath,
    /// Its lines as they are shown.
    pub view: LogView,
    /// How following it stands.
    pub state: LogState,
    /// Whether it is followed with `sudo`.
    pub root: bool,
    /// Counts the times it was followed, so that an earlier one no longer reports.
    round: u64,
    /// Keeps `tail` running; letting go of it ends that.
    input: Option<Input>,
}

/// All followed files, in the order they were opened.
#[derive(Default)]
pub struct Logs {
    all: Vec<Log>,
    next_id: u64,
}

impl EventEmitter<SudoAsk> for Logs {}

impl Logs {
    /// The logs of a server.
    pub fn of<'a>(&'a self, server: &'a ServerId) -> impl Iterator<Item = &'a Log> {
        self.all.iter().filter(move |log| log.server == *server)
    }

    /// The log with this id.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&Log> {
        self.all.iter().find(|log| log.id == id)
    }

    /// Follows a file of a server and returns the id of its log, which may be one that is
    /// open for it already. `None` if too many are open.
    pub fn open(
        &mut self,
        server: ServerId,
        path: RemotePath,
        files: Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let same = self.of(&server).find(|log| log.path == path);
        if let Some((id, following)) = same.map(|log| (log.id, log.state == LogState::Following)) {
            if !following {
                self.follow_again(id, files, cx);
            }
            return Some(id);
        }
        if self.of(&server).count() >= MOST_LOGS {
            return None;
        }
        self.next_id += 1;
        let id = self.next_id;
        self.all.push(Log {
            id,
            server,
            path,
            view: LogView::default(),
            state: LogState::Following,
            root: false,
            round: 0,
            input: None,
        });
        self.follow(id, files, cx);
        Some(id)
    }

    /// Follows a file again whose log has ended.
    pub fn follow_again(&mut self, id: u64, files: Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        self.change(id, cx, |log| log.view.again());
        self.follow(id, files, cx);
    }

    /// Follows a file with `sudo` from now on. Also the next try once the password is
    /// known.
    pub fn follow_as_root(&mut self, id: u64, files: Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        self.change(id, cx, |log| log.root = true);
        self.follow_again(id, files, cx);
    }

    /// Ends a log and forgets its lines.
    pub fn close(&mut self, id: u64, cx: &mut Context<Self>) {
        self.all.retain(|log| log.id != id);
        cx.notify();
    }

    /// Ends the logs of a server.
    pub fn close_for(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        self.all.retain(|log| log.server != *server);
        cx.notify();
    }

    /// Holds the lines of a log where they are, or lets them go on.
    pub fn toggle_pause(&mut self, id: u64, cx: &mut Context<Self>) {
        self.change(id, cx, |log| log.view.toggle_pause());
    }

    /// Shows other lines of a log.
    pub fn set_filter(&mut self, id: u64, filter: LogFilter, cx: &mut Context<Self>) {
        self.change(id, cx, |log| log.view.set_filter(filter));
    }

    fn change(&mut self, id: u64, cx: &mut Context<Self>, change: impl FnOnce(&mut Log)) {
        if let Some(log) = self.all.iter_mut().find(|log| log.id == id) {
            change(log);
            cx.notify();
        }
    }

    fn follow(&mut self, id: u64, files: Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        let Some(log) = self.all.iter_mut().find(|log| log.id == id) else {
            return;
        };
        log.round += 1;
        log.state = LogState::Following;
        let round = log.round;
        let work = if log.root {
            files.follow_as_root(log.path.clone())
        } else {
            files.follow(log.path.clone())
        };
        cx.spawn(async move |this, cx| match work.await {
            Ok(Execution {
                input, mut events, ..
            }) => {
                let hold = |this: &mut Self, _: &mut Context<Self>| this.hold(id, round, input);
                if matches!(this.update(cx, hold), Ok(true)) {
                    Self::read(&this, (id, round), &mut events, cx).await;
                }
            }
            Err(error) => {
                let refuse = |this: &mut Self, cx: &mut Context<Self>| {
                    this.refuse((id, round), &error, files, cx);
                };
                // Nobody is left to tell once the window is gone.
                this.update(cx, refuse).ok();
            }
        })
        .detach();
        cx.notify();
    }

    /// The log, unless it is gone or has been followed anew since.
    fn current(&mut self, (id, round): (u64, u64)) -> Option<&mut Log> {
        let log = self.all.iter_mut().find(|log| log.id == id);
        log.filter(|log| log.round == round)
    }

    /// Keeps what keeps `tail` running. Whether anybody still wants it.
    fn hold(&mut self, id: u64, round: u64, input: Input) -> bool {
        let log = self.current((id, round));
        log.map(|log| log.input = Some(input)).is_some()
    }

    /// Takes in what the server reports until it ends or nobody wants it any more.
    async fn read(
        this: &WeakEntity<Self>,
        of: (u64, u64),
        events: &mut ExecutionEvents,
        cx: &mut AsyncApp,
    ) {
        loop {
            let event = events.next().await;
            // The end of the reports without an end of the program: the connection is gone.
            let event = event.unwrap_or(ExecutionEvent::Ended(Finish::Lost));
            let take = |this: &mut Self, cx: &mut Context<Self>| this.take(of, event, events, cx);
            if !matches!(this.update(cx, take), Ok(true)) {
                break;
            }
            cx.background_executor().timer(PAUSE).await;
        }
    }

    /// Takes in a report and what has piled up behind it. Whether more may come.
    fn take(
        &mut self,
        of: (u64, u64),
        first: ExecutionEvent,
        events: &mut ExecutionEvents,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(log) = self.current(of) else {
            return false;
        };
        cx.notify();
        let mut event = Some(first);
        let mut taken = 0;
        while let Some(report) = event {
            match report {
                ExecutionEvent::Output { bytes, error } => log.view.push(&bytes, error),
                ExecutionEvent::Ended(finish) => {
                    log.state = LogState::Ended(finish);
                    log.input = None;
                    return false;
                }
            }
            taken += 1;
            event = (taken < PIECES).then(|| events.waiting()).flatten();
        }
        true
    }

    /// Notes why a file is not followed. What only `sudo` lacks is asked for.
    fn refuse(
        &mut self,
        of: (u64, u64),
        error: &RemoteError,
        files: Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) {
        let Some(log) = self.current(of) else {
            return;
        };
        cx.notify();
        let Some(problem) = SudoProblem::of(error) else {
            log.state = LogState::Refused(crate::strings::remote_error(error));
            return;
        };
        log.state = LogState::AwaitsRoot;
        cx.emit(SudoAsk {
            job: RootJob::Log(log.id),
            server: log.server.clone(),
            files,
            problem,
        });
    }
}

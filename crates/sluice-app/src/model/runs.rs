//! The server commands of every tab together: those that run and the last ones of each
//! server. Their output is only kept here, never saved or logged.

mod run;

use std::{sync::Arc, time::Duration};

use gpui_kit::{AsyncApp, Context, EventEmitter, WeakEntity};
use sluice_core::{RemotePath, ServerCommand, ServerId};
use sluice_remote::{ExecutionEvent, ExecutionEvents, Finish, RemoteFs, Stopper};

pub use run::{Run, RunState};

/// How many runs of a server are kept.
const KEPT: usize = 10;
/// How often the running time is drawn anew.
const TICK: Duration = Duration::from_secs(1);
/// How long output gathers before it is drawn, so that a flood of it never freezes the window.
const PAUSE: Duration = Duration::from_millis(30);
/// How much is taken in at once before the window gets its turn.
const PIECES: usize = 64;

/// What to run.
pub struct Request {
    /// The server it belongs to.
    pub server: ServerId,
    /// The command as it is saved.
    pub command: ServerCommand,
    /// Where it runs, `None` for the home folder.
    pub folder: Option<RemotePath>,
}

/// A command has ended.
pub struct Finished {
    /// Which run it was.
    pub id: u64,
    /// The server it ran on.
    pub server: ServerId,
    /// The name of the command.
    pub name: String,
    /// Whether it ended with code 0.
    pub good: bool,
    /// How long it ran.
    pub took: Duration,
}

/// All runs, the newest first.
#[derive(Default)]
pub struct Runs {
    all: Vec<Run>,
    next_id: u64,
    ticking: bool,
}

impl EventEmitter<Finished> for Runs {}

impl Runs {
    /// The runs of a server, the newest first.
    pub fn of<'a>(&'a self, server: &'a ServerId) -> impl Iterator<Item = &'a Run> {
        self.all.iter().filter(move |run| run.server == *server)
    }

    /// The run with this id.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&Run> {
        self.all.iter().find(|run| run.id == id)
    }

    /// How many commands of a server are running.
    #[must_use]
    pub fn running_on(&self, server: &ServerId) -> usize {
        self.of(server).filter(|run| run.is_running()).count()
    }

    /// How many commands are running.
    #[must_use]
    pub fn running(&self) -> usize {
        self.all.iter().filter(|run| run.is_running()).count()
    }

    /// Whether this command is running, which it cannot do twice at once.
    #[must_use]
    pub fn is_running(&self, server: &ServerId, command: &ServerCommand) -> bool {
        self.of(server)
            .any(|run| run.command.id == command.id && run.is_running())
    }

    /// Starts a command and returns the id of its run, or `None` if it is running already.
    pub fn start(
        &mut self,
        request: Request,
        files: Arc<dyn RemoteFs>,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        if self.is_running(&request.server, &request.command) {
            return None;
        }
        self.next_id += 1;
        let id = self.next_id;
        let line = request.command.line.clone();
        let folder = request.folder.clone();
        let run = Run::new(id, request, cx.background_executor().now());
        let server = run.server.clone();
        self.all.insert(0, run);
        self.forget_old(&server);
        cx.spawn(async move |this, cx| {
            let started = files.execute(line, folder).await;
            match started {
                Ok(mut execution) => {
                    let stopper = execution.stopper.clone();
                    if Self::attach(&this, id, stopper, cx) {
                        Self::follow(&this, id, &mut execution.events, cx).await;
                    }
                }
                Err(error) => {
                    let why = crate::strings::remote_error(&error);
                    // Nobody is left to tell once the window is gone.
                    this.update(cx, |this, cx| this.refuse(id, why, cx)).ok();
                }
            }
        })
        .detach();
        self.tick(cx);
        cx.notify();
        Some(id)
    }

    /// Asks a command to end.
    pub fn stop(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(run) = self.all.iter_mut().find(|run| run.id == id) {
            run.stop();
            cx.notify();
        }
    }

    /// Asks every command of a server to end.
    pub fn stop_for(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        for run in self.all.iter_mut().filter(|run| run.server == *server) {
            run.stop();
        }
        cx.notify();
    }

    /// Asks every command to end.
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        for run in &mut self.all {
            run.stop();
        }
        cx.notify();
    }

    /// Drops the runs of a server beyond the number that is kept.
    fn forget_old(&mut self, server: &ServerId) {
        let mut seen = 0;
        self.all.retain(|run| {
            seen += usize::from(run.server == *server);
            run.server != *server || seen <= KEPT || run.is_running()
        });
    }

    fn attach(this: &WeakEntity<Self>, id: u64, stopper: Stopper, cx: &mut AsyncApp) -> bool {
        let attach = |this: &mut Self, _: &mut Context<Self>| {
            if let Some(run) = this.all.iter_mut().find(|run| run.id == id) {
                run.attach(stopper);
            }
        };
        this.update(cx, attach).is_ok()
    }

    /// Takes in what the command reports until it has ended.
    async fn follow(
        this: &WeakEntity<Self>,
        id: u64,
        events: &mut ExecutionEvents,
        cx: &mut AsyncApp,
    ) {
        loop {
            let event = events.next().await;
            // The end of the reports without an end of the command: the connection is gone.
            let event = event.unwrap_or(ExecutionEvent::Ended(Finish::Lost));
            let take = |this: &mut Self, cx: &mut Context<Self>| this.take(id, event, events, cx);
            if !matches!(this.update(cx, take), Ok(true)) {
                break;
            }
            cx.background_executor().timer(PAUSE).await;
        }
    }

    /// Takes in a report and what has piled up behind it. Whether more may come.
    fn take(
        &mut self,
        id: u64,
        first: ExecutionEvent,
        events: &mut ExecutionEvents,
        cx: &mut Context<Self>,
    ) -> bool {
        let now = cx.background_executor().now();
        let Some(run) = self.all.iter_mut().find(|run| run.id == id) else {
            return false;
        };
        let mut event = Some(first);
        let mut taken = 0;
        while let Some(report) = event {
            match report {
                ExecutionEvent::Output { bytes, error } => run.output.push(&bytes, error),
                ExecutionEvent::Ended(finish) => {
                    let finished = run.end(RunState::Ended(finish), now);
                    cx.emit(finished);
                    cx.notify();
                    return false;
                }
            }
            taken += 1;
            event = (taken < PIECES).then(|| events.waiting()).flatten();
        }
        cx.notify();
        true
    }

    fn refuse(&mut self, id: u64, why: gpui_kit::SharedString, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(run) = self.all.iter_mut().find(|run| run.id == id) {
            let finished = run.end(RunState::Refused(why), now);
            cx.emit(finished);
            cx.notify();
        }
    }

    /// Draws the running times anew as long as something runs.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = this.update(cx, |this, cx| {
                    this.ticking = this.running() > 0;
                    cx.notify();
                    this.ticking
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
}

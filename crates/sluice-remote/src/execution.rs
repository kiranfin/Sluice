//! A command that runs on a server: what it writes, stopping it and how it ended. It works
//! on any executor.

use tokio::sync::mpsc;

/// How many pieces of output may wait until the server has to wait too.
const WAITING_CHUNKS: usize = 64;

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finish {
    /// With this exit code.
    Code(u32),
    /// Ended by a signal, such as `TERM`.
    Signal(String),
    /// The server did not say how. After a stop the program may still run.
    Unknown,
    /// The folder cannot be entered, so the command was not run.
    NoFolder,
    /// This login runs no commands, for example one that only transfers files.
    NoCommands,
    /// The connection ended first. Whether the command finished is not known.
    Lost,
}

/// What a running command reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionEvent {
    /// A piece of output, cut anywhere.
    Output {
        /// As it came.
        bytes: Vec<u8>,
        /// Whether it is error output.
        error: bool,
    },
    /// The last thing that is reported.
    Ended(Finish),
}

/// What a command reports, in order.
#[derive(Debug)]
pub struct ExecutionEvents(mpsc::Receiver<ExecutionEvent>);

impl ExecutionEvents {
    /// The next report, or `None` if there is nothing more.
    pub async fn next(&mut self) -> Option<ExecutionEvent> {
        self.0.recv().await
    }

    /// The next report if one is already there.
    pub fn waiting(&mut self) -> Option<ExecutionEvent> {
        self.0.try_recv().ok()
    }
}

/// How a command is asked to end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// With the signal to end, which a program may take its time over.
    Ask,
    /// At once. A `sudo` that waits for its password counts anything else as a failed
    /// login.
    Kill,
}

/// Asks a command to end. Letting go of it leaves the command running.
#[derive(Debug, Clone)]
pub struct Stopper(mpsc::UnboundedSender<Stop>);

impl Stopper {
    /// Sends the signal to end.
    pub fn stop(&self) {
        self.send(Stop::Ask);
    }

    /// Ends it without asking.
    pub fn kill(&self) {
        self.send(Stop::Kill);
    }

    fn send(&self, stop: Stop) {
        // Fails only once the command has ended, which its events say.
        let _ = self.0.send(stop);
    }
}

/// What goes into a running program. Letting go of it closes the input.
#[derive(Debug)]
pub struct Input(Option<mpsc::Sender<Vec<u8>>>);

impl Input {
    /// Sends bytes to the program, and waits while it does not read. Returns whether they
    /// were taken, which they are not once the input is closed or the program has ended.
    pub async fn send(&self, bytes: Vec<u8>) -> bool {
        match &self.0 {
            Some(sender) => sender.send(bytes).await.is_ok(),
            None => false,
        }
    }

    /// Nothing more follows, which a program that reads takes as the end.
    pub fn close(&mut self) {
        self.0 = None;
    }
}

/// A running command as its user holds it.
#[derive(Debug)]
pub struct Execution {
    /// Ends it.
    pub stopper: Stopper,
    /// What it reads.
    pub input: Input,
    /// What it reports.
    pub events: ExecutionEvents,
}

/// The other end of an [`Execution`], for whoever runs it.
#[derive(Debug)]
pub struct ExecutionPeer {
    /// Each time it is asked to end.
    pub stops: mpsc::UnboundedReceiver<Stop>,
    /// What is sent to it. It ends once the input is closed.
    pub input: mpsc::Receiver<Vec<u8>>,
    /// Takes the reports.
    pub events: mpsc::Sender<ExecutionEvent>,
}

impl Execution {
    /// Both ends of a new execution.
    #[must_use]
    pub fn pair() -> (Self, ExecutionPeer) {
        let (stopper, stops) = mpsc::unbounded_channel();
        let (sender, input) = mpsc::channel(WAITING_CHUNKS);
        let (events, received) = mpsc::channel(WAITING_CHUNKS);
        let execution = Self {
            stopper: Stopper(stopper),
            input: Input(Some(sender)),
            events: ExecutionEvents(received),
        };
        let peer = ExecutionPeer {
            stops,
            input,
            events,
        };
        (execution, peer)
    }
}

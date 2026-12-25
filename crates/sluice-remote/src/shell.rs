//! A shell on a server, as two one way streams that work on any executor.

use sluice_core::TerminalSize;
use tokio::sync::mpsc;

/// How many pieces of output may wait until the server has to wait too.
const WAITING_CHUNKS: usize = 64;

/// What goes to a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellRequest {
    /// What the user types or pastes.
    Data(Vec<u8>),
    /// The terminal has another size.
    Resize(TerminalSize),
}

/// Types into a shell and changes its size. Dropping every copy closes the shell.
#[derive(Debug, Clone)]
pub struct ShellInput(mpsc::UnboundedSender<ShellRequest>);

impl ShellInput {
    /// Sends what was typed.
    pub fn write(&self, data: Vec<u8>) {
        self.send(ShellRequest::Data(data));
    }

    /// Tells the programs in the shell how much room they have.
    pub fn resize(&self, size: TerminalSize) {
        self.send(ShellRequest::Resize(size));
    }

    fn send(&self, request: ShellRequest) {
        // Fails only once the shell has ended, which the output says.
        let _ = self.0.send(request);
    }
}

/// What a shell writes.
#[derive(Debug)]
pub struct ShellOutput(mpsc::Receiver<Vec<u8>>);

impl ShellOutput {
    /// The next piece, or `None` once the shell has ended.
    pub async fn next(&mut self) -> Option<Vec<u8>> {
        self.0.recv().await
    }

    /// The next piece if one is already there.
    pub fn waiting(&mut self) -> Option<Vec<u8>> {
        self.0.try_recv().ok()
    }
}

/// A shell as its user holds it.
#[derive(Debug)]
pub struct Shell {
    /// Where typing goes.
    pub input: ShellInput,
    /// Where the output comes from.
    pub output: ShellOutput,
    /// Whether a folder was asked for and the shell started in the home folder instead.
    pub outside_folder: bool,
}

/// The other end of a [`Shell`], for whoever runs it.
#[derive(Debug)]
pub struct ShellPeer {
    /// What the user sends.
    pub requests: mpsc::UnboundedReceiver<ShellRequest>,
    /// Takes the output.
    pub output: mpsc::Sender<Vec<u8>>,
}

impl Shell {
    /// Both ends of a new shell.
    #[must_use]
    pub fn pair() -> (Self, ShellPeer) {
        let (input, requests) = mpsc::unbounded_channel();
        let (output, received) = mpsc::channel(WAITING_CHUNKS);
        let shell = Self {
            input: ShellInput(input),
            output: ShellOutput(received),
            outside_folder: false,
        };
        (shell, ShellPeer { requests, output })
    }
}

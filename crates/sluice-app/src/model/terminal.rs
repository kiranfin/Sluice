//! The terminal of one tab: a shell on its server and the screen it writes to. It runs on
//! while other tabs are in front.

mod screen;

use std::time::Duration;

use gpui_kit::{AsyncApp, Context, Entity, SharedString, Subscription, Task, WeakEntity};
use sluice_core::{
    KeyPress, Protocol, RemotePath, TerminalSize, key_bytes, paste_bytes, shell_quote,
};
use sluice_remote::{RemoteError, Shell, ShellInput, ShellOutput};

use super::{Phase, Session};
use crate::strings;

pub(crate) use screen::{Grain, Screen, ScreenLink, Spot};

/// Output taken in one go before the window gets to draw again.
const BATCH: usize = 256 * 1024;
/// How long the window gets for that while output keeps coming.
const BREATH: Duration = Duration::from_millis(8);

/// How far the shell has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ShellStatus {
    /// Not started yet, or ended with its connection.
    Closed,
    /// Waiting for the server.
    Opening,
    /// Running.
    Open,
    /// The shell has ended. What it showed stays readable.
    Ended,
    /// It did not start; the message says why.
    Failed(SharedString),
}

/// What became of asking the terminal to go to a folder.
pub(crate) enum Went {
    /// A new shell starts there.
    Starts,
    /// The line stands in the running shell and waits for Enter.
    Typed,
    /// The name of the folder cannot be typed.
    Unwritable,
}

/// One shell and its screen.
pub(crate) struct Terminal {
    session: Entity<Session>,
    status: ShellStatus,
    /// The connection the shell belongs to.
    attempt: u64,
    screen: Option<Screen>,
    input: Option<ShellInput>,
    size: TerminalSize,
    /// Where the next shell starts, instead of the home folder.
    folder: Option<RemotePath>,
    /// Reads the output. Dropping it closes the shell.
    reader: Option<Task<()>>,
    _session: Subscription,
}

impl Terminal {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let watched = cx.observe(&session, |this, _, cx| this.follow(cx));
        Self {
            session,
            status: ShellStatus::Closed,
            attempt: 0,
            screen: None,
            input: None,
            size: TerminalSize::default(),
            folder: None,
            reader: None,
            _session: watched,
        }
    }

    /// Whether the connection can have a shell.
    pub(crate) fn available(session: &Entity<Session>, cx: &gpui_kit::App) -> bool {
        let session = session.read(cx);
        matches!(session.phase(), Phase::Connected(_))
            && session
                .server(cx)
                .is_some_and(|server| server.protocol == Protocol::Sftp)
    }

    /// Whether its connection can have a shell right now.
    pub(crate) fn connected(&self, cx: &gpui_kit::App) -> bool {
        Self::available(&self.session, cx)
    }

    pub(crate) fn status(&self) -> &ShellStatus {
        &self.status
    }

    pub(crate) fn screen(&self) -> Option<&Screen> {
        self.screen.as_ref()
    }

    /// Changes what the screen shows, such as the selection.
    pub(crate) fn change(&mut self, change: impl FnOnce(&mut Screen), cx: &mut Context<Self>) {
        if let Some(screen) = &mut self.screen {
            change(screen);
            cx.notify();
        }
    }

    /// Whether [`Self::fit`] would do something.
    pub(crate) fn needs(&self, size: TerminalSize, cx: &gpui_kit::App) -> bool {
        let start = self.status == ShellStatus::Closed && Self::available(&self.session, cx);
        size != self.size || start
    }

    /// Takes the room the terminal has on screen, and starts the shell the first time.
    pub(crate) fn fit(&mut self, size: TerminalSize, cx: &mut Context<Self>) {
        if size != self.size {
            self.size = size;
            if let Some(screen) = &mut self.screen {
                screen.resize(size);
            }
            if let Some(input) = &self.input {
                input.resize(size);
            }
            cx.notify();
        }
        if self.status == ShellStatus::Closed {
            self.open(cx);
        }
    }

    /// Starts a new shell in place of the old one.
    pub(crate) fn restart(&mut self, cx: &mut Context<Self>) {
        self.reset(cx);
        self.open(cx);
    }

    /// Takes the terminal to a folder of the server. A running shell only gets the line, as a
    /// program may be in front of it; otherwise a new shell starts there.
    pub(crate) fn go_to(&mut self, folder: RemotePath, cx: &mut Context<Self>) -> Went {
        if self.status == ShellStatus::Open {
            let Some(word) = shell_quote(folder.as_str()) else {
                return Went::Unwritable;
            };
            self.paste(&format!("cd {word}"), cx);
            return Went::Typed;
        }
        self.reset(cx);
        self.folder = Some(folder);
        Went::Starts
    }

    fn open(&mut self, cx: &mut Context<Self>) {
        if !Self::available(&self.session, cx) {
            return;
        }
        let session = self.session.read(cx);
        let Phase::Connected(files) = session.phase() else {
            return;
        };
        let opening = files.shell(self.size, self.folder.clone());
        self.attempt = session.attempt();
        self.status = ShellStatus::Opening;
        let asked = self.size;
        self.reader = Some(cx.spawn(async move |this, cx| {
            let shell = opening.await;
            // The terminal is gone with its tab; then the shell is dropped and closes.
            let Ok(Some(output)) = this.update(cx, |this, cx| this.arrived(shell, asked, cx))
            else {
                return;
            };
            read(this, output, cx).await;
        }));
        cx.notify();
    }

    fn arrived(
        &mut self,
        shell: Result<Shell, RemoteError>,
        asked: TerminalSize,
        cx: &mut Context<Self>,
    ) -> Option<ShellOutput> {
        cx.notify();
        match shell {
            Ok(shell) => {
                // The window may have changed while the server answered.
                if asked != self.size {
                    shell.input.resize(self.size);
                }
                let mut screen = Screen::new(self.size, shell.input.clone());
                if shell.outside_folder {
                    let note = format!("{}\r\n", strings::SHELL_OUTSIDE_FOLDER);
                    screen.feed(note.as_bytes());
                }
                self.folder = None;
                self.screen = Some(screen);
                self.input = Some(shell.input);
                self.status = ShellStatus::Open;
                Some(shell.output)
            }
            Err(error) => {
                tracing::warn!(%error, "no shell");
                self.status = ShellStatus::Failed(strings::remote_error(&error));
                None
            }
        }
    }

    fn feed(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        self.change(|screen| screen.feed(bytes), cx);
    }

    fn ended(&mut self, cx: &mut Context<Self>) {
        self.input = None;
        self.status = ShellStatus::Ended;
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.reader = None;
        self.input = None;
        self.screen = None;
        self.status = ShellStatus::Closed;
        cx.notify();
    }

    /// The shell ends with its connection.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let same = session.attempt() == self.attempt && Self::available(&self.session, cx);
        if self.status != ShellStatus::Closed && !same {
            // The folder was one of the server before.
            self.folder = None;
            self.reset(cx);
        }
        // A terminal on screen starts a new shell when its connection is back.
        cx.notify();
    }

    /// Sends what was typed. The screen goes back to the end, as the answer appears there.
    pub(crate) fn send(&mut self, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let Some(input) = &self.input else {
            return;
        };
        input.write(bytes);
        self.change(
            |screen| {
                screen.scroll_to_end();
                screen.clear_selection();
            },
            cx,
        );
    }

    /// Sends the code of a key that does not type a character; `false` if it has none.
    pub(crate) fn key(&mut self, press: &KeyPress<'_>, cx: &mut Context<Self>) -> bool {
        let application = self.screen.as_ref().is_some_and(Screen::application_cursor);
        let Some(bytes) = key_bytes(press, application) else {
            return false;
        };
        self.send(bytes, cx);
        true
    }

    /// Sends a text from the clipboard, marked as pasted where the shell wants that.
    pub(crate) fn paste(&mut self, text: &str, cx: &mut Context<Self>) {
        let bracketed = self.screen.as_ref().is_some_and(Screen::bracketed_paste);
        self.send(paste_bytes(text, bracketed), cx);
    }

    /// Turns the wheel by `lines`, back into the history if positive.
    pub(crate) fn wheel(&mut self, lines: i32, cx: &mut Context<Self>) {
        let arrows = self.screen.as_ref().is_some_and(Screen::wheel_as_arrows);
        if !arrows {
            return self.change(|screen| screen.scroll(lines), cx);
        }
        let key = if lines > 0 { "up" } else { "down" };
        for _ in 0..lines.unsigned_abs() {
            let press = KeyPress {
                key,
                ..KeyPress::default()
            };
            self.key(&press, cx);
        }
    }
}

/// Feeds the screen until the shell ends.
async fn read(this: WeakEntity<Terminal>, mut output: ShellOutput, cx: &mut AsyncApp) {
    while let Some(mut batch) = output.next().await {
        while batch.len() < BATCH
            && let Some(more) = output.waiting()
        {
            batch.extend(more);
        }
        if this.update(cx, |this, cx| this.feed(&batch, cx)).is_err() {
            return;
        }
        if batch.len() >= BATCH {
            cx.background_executor().timer(BREATH).await;
        }
    }
    // Nobody to tell once the terminal is gone.
    this.update(cx, Terminal::ended).ok();
}

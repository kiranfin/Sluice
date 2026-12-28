//! Following files against the Docker servers, one with GNU programs and one with the ones
//! of `BusyBox`.

use std::time::Duration;

use sluice_core::{LogView, RemotePath, TailNote};
use sluice_remote::{Execution, ExecutionEvent, Finish};
use tokio::time::{sleep, timeout};

use crate::{commands::ran, support::Sandbox, test_server};

const SERVERS: [u16; 2] = [test_server::SSH_PORT, test_server::BUSYBOX_PORT];

/// What has been read of one followed file.
struct Followed {
    execution: Execution,
    view: LogView,
}

impl Followed {
    async fn start(sandbox: &Sandbox, path: &RemotePath) -> Self {
        let execution = sandbox.files.follow(path.clone()).await.expect("followed");
        Self {
            execution,
            view: LogView::default(),
        }
    }

    fn shown(&self) -> Vec<&str> {
        let rows = (0..self.view.len()).filter_map(|index| self.view.row(index));
        rows.filter(|row| row.note.is_none())
            .map(|row| row.text)
            .collect()
    }

    /// Whether `tail` has said this about the file, at any time.
    fn noted(&self, note: &TailNote) -> bool {
        let mut rows = (0..self.view.len()).filter_map(|index| self.view.row(index));
        rows.any(|row| row.note == Some(note))
    }

    /// Reads until `enough` says so, or until the end, whose reason is returned.
    async fn read_until(&mut self, enough: impl Fn(&Self) -> bool) -> Option<Finish> {
        let reading = async {
            while !enough(self) {
                match self.execution.events.next().await.expect("an end is told") {
                    ExecutionEvent::Output { bytes, error } => self.view.push(&bytes, error),
                    ExecutionEvent::Ended(finish) => return Some(finish),
                }
            }
            None
        };
        timeout(Duration::from_secs(30), reading)
            .await
            .expect("in time")
    }

    async fn line(&mut self, line: &str) {
        let end = self
            .read_until(|so_far| so_far.shown().contains(&line))
            .await;
        assert_eq!(end, None, "ended before {line}");
    }
}

/// Runs a line on the server and expects it to work.
async fn server(sandbox: &Sandbox, line: String) -> String {
    let ran = ran(&sandbox.files, &line, Some(sandbox.folder.clone())).await;
    assert_eq!(ran.finish, Finish::Code(0), "{line}: {}", ran.errors);
    ran.output
}

/// How many programs on the server have `text` in their arguments.
pub async fn running(sandbox: &Sandbox, text: &str) -> String {
    // The brackets keep the search from finding itself.
    let pattern = text.replacen('/', "[/]", 1);
    let count = format!(
        "for p in /proc/[0-9]*/cmdline; do tr '\\0' ' ' < $p; echo; done 2>/dev/null \
         | grep -c '{pattern}' || true"
    );
    server(sandbox, count).await
}

/// Waits until no program names `text` any more.
pub async fn nothing_stays(sandbox: &Sandbox, text: &str) {
    for _ in 0..50 {
        if running(sandbox, text).await == "0\n" {
            return;
        }
        sleep(Duration::from_millis(100)).await;
    }
    panic!("a program stays behind");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn the_last_lines_and_what_is_added_arrive_and_letting_go_ends_tail() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        server(&sandbox, "seq 1 600 > app.log".into()).await;
        let path = sandbox.folder.join("app.log").expect("name");
        let mut log = Followed::start(&sandbox, &path).await;

        log.line("600").await;
        assert_eq!(log.shown().first(), Some(&"101"), "the last 500 lines");
        server(&sandbox, "echo '[error] later' >> app.log".into()).await;
        log.line("[error] later").await;

        log.execution.input.close();
        let finish = log.read_until(|_| false).await;

        assert_eq!(finish, Some(Finish::Signal("TERM".into())), "port {port}");
        nothing_stays(&sandbox, path.as_str()).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_cut_connection_leaves_no_tail_behind() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        let other = Sandbox::new(port).await;
        server(&sandbox, "echo quiet > app.log".into()).await;
        let path = sandbox.folder.join("app.log").expect("name");
        let mut log = Followed::start(&sandbox, &path).await;
        log.line("quiet").await;

        // The parent of `tail` is the process that serves its connection.
        let kill = format!(
            "for p in /proc/[0-9]*; do case \"$(tr '\\0' ' ' < $p/cmdline 2>/dev/null)\" in \
             'tail -n 500 -F -- {} ') kill -KILL $(sed -n 's/^PPid:.//p' $p/status);; esac; done",
            path.as_str()
        );
        server(&other, kill).await;
        let finish = log.read_until(|_| false).await;

        assert_eq!(finish, Some(Finish::Lost), "port {port}");
        nothing_stays(&other, path.as_str()).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_missing_file_is_told_and_followed_once_it_is_there_and_replaced() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        let path = sandbox.folder.join("late.log").expect("name");
        let mut log = Followed::start(&sandbox, &path).await;
        let note = |note: TailNote| move |log: &Followed| log.view.last_note() == Some(&note);

        log.read_until(note(TailNote::Missing)).await;
        server(&sandbox, "echo first > late.log".into()).await;
        log.line("first").await;

        server(&sandbox, "echo next > new && mv new late.log".into()).await;
        // The line comes on the normal output and the note on the error output, so either
        // may arrive first.
        let replaced = |so_far: &Followed| {
            so_far.shown().contains(&"next") && so_far.noted(&TailNote::Replaced)
        };
        assert_eq!(log.read_until(replaced).await, None, "port {port}");

        server(&sandbox, "rm late.log".into()).await;
        log.read_until(note(TailNote::Gone)).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_file_that_may_not_be_read_ends_with_a_word_about_it() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        server(
            &sandbox,
            "echo secret > shut.log && chmod 000 shut.log".into(),
        )
        .await;
        let path = sandbox.folder.join("shut.log").expect("name");
        let mut log = Followed::start(&sandbox, &path).await;

        let finish = log.read_until(|_| false).await;

        assert_eq!(finish, Some(Finish::Code(0)), "port {port}");
        assert_eq!(log.view.last_note(), Some(&TailNote::Denied));
        assert_eq!(log.shown(), Vec::<&str>::new());
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_account_that_only_transfers_files_is_given_up_on() {
    let sandbox = Sandbox::for_user(test_server::SSH_PORT, test_server::FILES_USER).await;
    let path = sandbox.folder.join("app.log").expect("name");
    let mut log = Followed::start(&sandbox, &path).await;

    let finish = log.read_until(|_| false).await;

    assert_eq!(finish, Some(Finish::NoCommands));
}

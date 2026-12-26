//! Server commands against the Docker OpenSSH server.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use secrecy::SecretString;
use sluice_core::{Protocol, RemotePath};
use sluice_remote::ssh::Credential;
use sluice_remote::{
    Connector, Execution, ExecutionEvent, Finish, NetworkConnector, Questions, RemoteFs, Target,
};
use tokio::time::timeout;

use crate::{support::Sandbox, test_server};

/// What a command wrote on both outputs and how it ended.
pub struct Ran {
    pub output: String,
    pub errors: String,
    pub finish: Finish,
}

/// Reads a command to its end.
pub async fn read_out(mut execution: Execution) -> Ran {
    let (mut output, mut errors) = (Vec::new(), Vec::new());
    let reading = async {
        while let Some(event) = execution.events.next().await {
            match event {
                ExecutionEvent::Output { bytes, error } if error => errors.extend(bytes),
                ExecutionEvent::Output { bytes, .. } => output.extend(bytes),
                ExecutionEvent::Ended(finish) => return finish,
            }
        }
        panic!("the command never said how it ended");
    };
    let finish = timeout(Duration::from_secs(30), reading)
        .await
        .expect("the command ends");
    Ran {
        output: String::from_utf8_lossy(&output).into_owned(),
        errors: String::from_utf8_lossy(&errors).into_owned(),
        finish,
    }
}

async fn start(files: &Arc<dyn RemoteFs>, line: &str, folder: Option<RemotePath>) -> Execution {
    files
        .execute(line.to_owned(), folder)
        .await
        .expect("started")
}

pub async fn ran(files: &Arc<dyn RemoteFs>, line: &str, folder: Option<RemotePath>) -> Ran {
    read_out(start(files, line, folder).await).await
}

/// Waits for the first output, after which the command surely runs.
async fn said_something(execution: &mut Execution) {
    let event = timeout(Duration::from_secs(20), execution.events.next())
        .await
        .expect("output in time");
    assert!(matches!(event, Some(ExecutionEvent::Output { .. })));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn output_error_output_and_the_exit_code_arrive() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let line = r#"echo "out $((6 * 7))"; echo broken >&2; cat; exit 3"#;

    let ran = ran(&sandbox.files, line, None).await;

    assert_eq!(ran.output, "out 42\n");
    assert_eq!(ran.errors, "broken\n");
    assert_eq!(ran.finish, Finish::Code(3));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn it_runs_in_the_login_shell_in_the_folder_however_that_is_named() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let folder = sandbox
        .folder
        .join(r"it's $(touch oops) \ now!")
        .expect("name");
    sandbox
        .files
        .make_folder(folder.clone())
        .await
        .expect("folder");
    let line = r#"pwd; shopt -q login_shell && echo login; echo 'a b' "$HOME""#;

    let ran = ran(&sandbox.files, line, Some(folder.clone())).await;

    let home = format!("/home/{}", test_server::USER);
    let expected = format!("{}\nlogin\na b {home}\n", folder.as_str());
    assert_eq!((ran.output, ran.finish), (expected, Finish::Code(0)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_missing_folder_means_nothing_runs() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let missing = sandbox.folder.join("gone").expect("name");
    let witness = sandbox.folder.join("ran").expect("name");
    let line = format!("touch {}", witness.as_str());

    let ran = ran(&sandbox.files, &line, Some(missing)).await;

    assert_eq!(ran.finish, Finish::NoFolder);
    assert_eq!((ran.output, ran.errors), (String::new(), String::new()));
    let listed = sandbox.files.list(sandbox.folder.clone()).await;
    assert_eq!(listed.expect("list").len(), 0);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_line_the_shell_cannot_read_is_an_error_of_the_command() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;

    let ran = ran(&sandbox.files, "echo 'open", None).await;

    assert!(matches!(ran.finish, Finish::Code(code) if code != 0));
    assert!(ran.errors.contains("matching"), "{}", ran.errors);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn stopping_ends_the_whole_command() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let line = "echo going; sleep 60 | cat; echo after";
    let mut execution = start(&sandbox.files, line, None).await;
    said_something(&mut execution).await;
    let asked = Instant::now();

    execution.stopper.stop();
    let ran = read_out(execution).await;

    assert_eq!(ran.finish, Finish::Signal("TERM".to_owned()));
    assert_eq!(ran.output, "");
    assert!(asked.elapsed() < Duration::from_secs(4));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_program_that_ignores_the_signal_is_given_up_without_an_end() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let line = "trap '' TERM; echo going; sleep 12";
    let mut execution = start(&sandbox.files, line, None).await;
    said_something(&mut execution).await;
    let asked = Instant::now();

    execution.stopper.stop();
    let ran = read_out(execution).await;

    assert_eq!(ran.finish, Finish::Unknown);
    assert!(asked.elapsed() >= Duration::from_secs(5));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_program_left_in_the_background_does_not_hold_the_command_up() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    let started = Instant::now();

    let ran = ran(&sandbox.files, "sleep 20 & echo done", None).await;

    assert_eq!(
        (ran.output.as_str(), ran.finish),
        ("done\n", Finish::Code(0))
    );
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_connection_that_ends_first_is_told() {
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;

    // The parent of the login shell is the process that serves this connection.
    let ran = ran(
        &sandbox.files,
        "echo going; kill -KILL $PPID; sleep 5",
        None,
    )
    .await;

    assert_eq!(ran.finish, Finish::Lost);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_account_that_only_transfers_files_runs_no_commands() {
    let connector = NetworkConnector::new().expect("network threads");
    let target = Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::FILES_USER.into(),
        via: None,
    };
    let key = connector
        .identify(target.clone(), None)
        .await
        .expect("test server is running");
    let password = Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()));
    let files = connector
        .connect(target, key, password, Questions::nobody())
        .await
        .expect("login");

    let ran = ran(&files, "rm -rf everything", None).await;

    assert_eq!(ran.finish, Finish::NoCommands);
    assert_eq!(ran.output, "");
}

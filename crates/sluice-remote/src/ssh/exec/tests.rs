use russh::keys::{HashAlg, PrivateKey, ssh_key::private::Ed25519Keypair};
use secrecy::SecretString;
use sluice_core::{HostKey, Protocol};

use super::*;
use crate::ssh::Credential;
use crate::ssh::stub::{PASSWORD, Server, serve};
use crate::{ExecutionEvent, Target};

const MARKER: &str = "sluice-1a-2b-0";

/// The words an `sh` would read in the command, as far as the quoting of ours goes.
fn words(command: &str) -> Vec<String> {
    let (mut words, mut word, mut quoted) = (Vec::new(), None::<String>, false);
    let mut letters = command.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\'' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            '\\' if !quoted => word.get_or_insert_default().extend(letters.next()),
            ' ' if !quoted => words.extend(word.take()),
            other => word.get_or_insert_default().push(other),
        }
    }
    words.extend(word);
    words
}

#[test]
fn folder_and_line_reach_the_script_as_single_words() {
    let lines = [
        "npm run build",
        r#"echo "a'b" \ ! $HOME `id`; rm -rf ~"#,
        "'; reboot; '",
    ];
    let folder = RemotePath::parse("/srv/it's $(here); x");
    for line in lines {
        let command = command(MARKER, Some(&folder), line).unwrap();
        let words = words(&command);
        assert_eq!(words[..4], ["exec", "sh", "-c", SCRIPT]);
        assert_eq!(words[4..7], ["sh", MARKER, folder.as_str()]);
        assert_eq!(words[8], line);
        assert_eq!(words.len(), 9);
    }
}

#[test]
fn without_a_folder_its_word_is_empty() {
    let command = command(MARKER, None, "ls").unwrap();
    assert_eq!(words(&command)[6], "");
}

#[test]
fn control_characters_are_never_sent() {
    let folder = RemotePath::parse("/srv/a\nb");
    assert_eq!(command(MARKER, Some(&folder), "ls"), None);
    assert_eq!(command(MARKER, None, "ls\nrm -rf x"), None);
}

#[test]
fn login_shells_read_the_script_as_it_is() {
    assert!(!SCRIPT.contains(['\'', '\\', '!', '\n']));
}

#[test]
fn output_begins_after_the_marker_however_it_is_cut() {
    let said = format!("welcome\nslu {MARKER}\nfirst\n");
    for cut in 0..said.len() {
        let mut marker = Marker::new(MARKER);
        let (start, rest) = said.as_bytes().split_at(cut);
        let mut output = Vec::new();
        for piece in [start, rest] {
            if let Passed::Output(bytes) = marker.pass(piece) {
                output.extend(bytes);
            }
        }
        assert_eq!(output, b"first\n", "cut at {cut}");
    }
}

#[test]
fn a_missing_folder_has_a_sign_of_its_own() {
    let mut marker = Marker::new(MARKER);
    assert_eq!(marker.pass(MARKER.as_bytes()), Passed::Nothing);
    assert_eq!(marker.pass(b"-nofolder\n"), Passed::NoFolder);
    assert!(!marker.has_passed());
}

fn state_after(said: &[u8], code: Option<u32>) -> State {
    let mut state = State::new(MARKER);
    state.written(said, false);
    if let Some(code) = code {
        state.ended(Finish::Code(code));
    }
    state
}

#[tokio::test]
async fn an_answer_without_the_marker_runs_no_commands() {
    let refused = b"This service allows sftp connections only.\n";
    assert_eq!(
        state_after(refused, Some(1)).finish(false),
        Finish::NoCommands
    );
    assert_eq!(state_after(b"", Some(0)).finish(false), Finish::NoCommands);
    assert_eq!(state_after(b"", None).finish(false), Finish::NoCommands);
    assert_eq!(state_after(b"", None).finish(true), Finish::Lost);
}

#[tokio::test]
async fn the_end_is_what_the_server_said_about_it() {
    let started = format!("{MARKER}\n");
    let started = started.as_bytes();
    assert_eq!(state_after(started, Some(3)).finish(false), Finish::Code(3));
    assert_eq!(state_after(started, Some(0)).finish(true), Finish::Code(0));
    assert_eq!(state_after(started, None).finish(true), Finish::Lost);
    assert_eq!(state_after(started, None).finish(false), Finish::Unknown);

    let mut stopped = state_after(b"", None);
    stopped.stop();
    assert_eq!(stopped.finish(false), Finish::Unknown);
}

#[test]
fn a_signal_the_server_made_up_keeps_only_letters() {
    assert_eq!(signal(&Sig::TERM), "TERM");
    let made_up = Sig::Custom("a\u{1b}[2J-b".repeat(20));
    assert_eq!(signal(&made_up), "a2Jba2Jba2Jba2Jb");
}

/// A connection to a server inside the test, whose programs say back what they read.
async fn connected() -> Arc<Connection> {
    let host_key = PrivateKey::from(Ed25519Keypair::from_seed(&[1; 32]));
    let fingerprint = host_key.public_key().fingerprint(HashAlg::Sha256);
    let server = Server {
        password_only: true,
        ..Server::default()
    };
    let target = Target {
        protocol: Protocol::Sftp,
        host: "127.0.0.1".into(),
        port: serve(server, host_key).await,
        user: "deploy".into(),
        via: None,
    };
    let trusted = HostKey {
        algorithm: "ssh-ed25519".into(),
        fingerprint: fingerprint.to_string(),
    };
    let password = Credential::Password(SecretString::from(PASSWORD));
    let connection = Connection::open(&target, &trusted, &password);
    Arc::new(connection.await.expect("a login"))
}

#[tokio::test]
async fn what_is_sent_arrives_and_closing_the_input_ends_the_program() {
    let connection = connected().await;
    let mut execution = connection
        .start("cat".to_owned(), State::new("M"))
        .await
        .expect("started");

    assert!(execution.input.send(b"hello".to_vec()).await);
    execution.input.close();
    assert!(!execution.input.send(b"late".to_vec()).await);

    let mut said = Vec::new();
    let finish = loop {
        match execution.events.next().await.expect("it says how it ended") {
            ExecutionEvent::Output { bytes, .. } => said.extend(bytes),
            ExecutionEvent::Ended(finish) => break finish,
        }
    };
    assert_eq!(said, b"hello");
    assert_eq!(finish, Finish::Code(0));
}

#[test]
fn a_program_that_never_starts_is_given_up_and_one_that_runs_is_not() {
    let patience = Duration::from_secs(15);
    let mut state = State::new(MARKER).within(patience);
    assert!(state.deadline.is_some());

    state.written(format!("{MARKER}\n").as_bytes(), false);
    assert_eq!(state.deadline, None);

    let silent = State::new(MARKER).within(patience);
    assert_eq!(silent.finish(false), Finish::NoCommands);
}

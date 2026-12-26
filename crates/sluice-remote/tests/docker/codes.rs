//! Logins that ask for a one-time code, against the `codes` server.

use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use aws_lc_rs::hmac;
use secrecy::SecretString;
use sluice_core::{Protocol, TerminalSize};
use sluice_remote::ssh::Credential;
use sluice_remote::{
    Connector, Control, Identity, NetworkConnector, Pending, Question, Questions, RemoteError,
    RemoteFs, Reply, Target,
};
use tokio::time::timeout;

use crate::{
    commands,
    support::{Sandbox, TempFolder, pattern},
    test_server,
};

/// Decodes the base32 that authenticator apps take.
fn base32(text: &str) -> Vec<u8> {
    let (mut bytes, mut buffer, mut bits) = (Vec::new(), 0_u32, 0);
    for letter in text.bytes() {
        let value = match letter {
            b'A'..=b'Z' => letter - b'A',
            _ => letter - b'2' + 26,
        };
        buffer = (buffer << 5 | u32::from(value)) & 0xfff;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from(buffer >> bits & 0xff).expect("one byte"));
        }
    }
    bytes
}

/// The code for this half minute, as an authenticator app shows it (RFC 6238).
pub fn code() -> String {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock");
    let counter = (since.as_secs() / 30).to_be_bytes();
    let key = hmac::Key::new(
        hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY,
        &base32(test_server::TOTP_SECRET),
    );
    let tag = hmac::sign(&key, &counter);
    let tag = tag.as_ref();
    let at = usize::from(tag[19] & 0x0f);
    let word = u32::from_be_bytes(tag[at..at + 4].try_into().expect("four bytes"));
    format!("{:06}", (word & 0x7fff_ffff) % 1_000_000)
}

fn target(user: &str) -> Target {
    Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::CODES_PORT,
        user: user.into(),
        via: None,
    }
}

fn password(value: &str) -> Credential {
    Credential::Password(SecretString::from(value.to_owned()))
}

fn key_file() -> Credential {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/servers/generated/id_ed25519");
    Credential::KeyFile {
        path,
        passphrase: None,
    }
}

async fn start(
    connector: &NetworkConnector,
    user: &str,
    credential: Credential,
    questions: Questions,
) -> Pending<Arc<dyn RemoteFs>> {
    let key: Identity = connector
        .identify(target(user), None)
        .await
        .expect("test server is running");
    connector.connect(target(user), key, credential, questions)
}

/// The labels of a server's questions.
fn labels(question: &Question) -> Vec<String> {
    match question {
        Question::Server { prompts, .. } => prompts.iter().map(|p| p.label.clone()).collect(),
        Question::Password => vec!["password".into()],
    }
}

fn give(reply: Reply, answer: String) {
    reply.answer(vec![SecretString::from(answer)]);
}

/// Logs in, giving `answer` to the only question there may be.
async fn log_in(
    connector: &NetworkConnector,
    user: &str,
    credential: Credential,
    answer: String,
) -> Result<Arc<dyn RemoteFs>, RemoteError> {
    let (questions, mut asked) = Questions::channel();
    let login = tokio::spawn(start(connector, user, credential, questions).await);
    let (question, reply) = asked.next().await.expect("a question");
    assert_eq!(labels(&question), ["Verification code:"]);
    let words = "Enter the code from your authenticator app.";
    assert!(matches!(&question, Question::Server { message, .. } if message == words));
    give(reply, answer);
    assert!(asked.next().await.is_none(), "asked only once");
    login.await.expect("task")
}

/// Three transfers at once, then a terminal and a command beside it, all without another
/// question.
async fn use_everything(files: Arc<dyn RemoteFs>) {
    let local = TempFolder::new();
    let home = files.home().await.expect("home");
    let folder = home
        .join(&format!("sluice-it-{}", sluice_core::unique_id()))
        .expect("name");
    files.make_folder(folder.clone()).await.expect("folder");
    let uploads: Vec<_> = (0..3)
        .map(|index| {
            let source = local.file(&format!("{index}.bin"), &pattern(3_000_000));
            let to = folder.join(&format!("{index}.bin")).expect("name");
            let job = Sandbox::upload(&source, &to);
            tokio::spawn(files.transfer(job, Arc::new(Control::default())))
        })
        .collect();
    for upload in uploads {
        upload.await.expect("task").expect("upload");
    }
    let size = TerminalSize {
        columns: 80,
        rows: 24,
    };
    let shell = files.shell(size, Some(folder.clone())).await;
    let mut shell = shell.expect("shell");
    shell.input.write(b"ls; echo $((6 * 7))\r".to_vec());
    read_until(&mut shell, "42").await;
    let ran = commands::ran(&files, "ls", Some(folder)).await;
    assert_eq!(ran.output, "0.bin\n1.bin\n2.bin\n");
}

async fn read_until(shell: &mut sluice_remote::Shell, wanted: &str) {
    let mut seen = Vec::new();
    timeout(Duration::from_secs(20), async {
        while let Some(bytes) = shell.output.next().await {
            seen.extend(bytes);
            if String::from_utf8_lossy(&seen).contains(wanted) {
                return;
            }
        }
        panic!("the shell ended before showing {wanted:?}");
    })
    .await
    .expect("output in time");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn password_and_code_log_in_once_for_everything() {
    let connector = NetworkConnector::new().expect("network threads");
    let credential = password(test_server::PASSWORD);

    let files = log_in(&connector, test_server::USER, credential, code())
        .await
        .expect("login");

    use_everything(files).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_key_and_a_code_share_a_connection_with_few_sessions() {
    let connector = NetworkConnector::new().expect("network threads");

    let files = log_in(&connector, test_server::KEY_USER, key_file(), code())
        .await
        .expect("login");

    // Three sessions fit: one transfer has to wait, and the terminal makes room.
    use_everything(files).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_wrong_code_or_password_is_told_apart_from_a_plain_refusal() {
    let connector = NetworkConnector::new().expect("network threads");
    let right = password(test_server::PASSWORD);

    let result = log_in(&connector, test_server::USER, right, "000000x".into()).await;
    assert!(matches!(result, Err(RemoteError::AnswerRejected)));

    // The server still asks for the code, so as not to tell which one was wrong.
    let result = log_in(&connector, test_server::USER, password("wrong"), code()).await;
    assert!(matches!(result, Err(RemoteError::AnswerRejected)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_server_that_stops_waiting_is_noticed() {
    let connector = NetworkConnector::new().expect("network threads");
    let (questions, mut asked) = Questions::channel();
    let credential = password(test_server::PASSWORD);
    let login = start(&connector, test_server::USER, credential, questions).await;
    let login = tokio::spawn(login);
    let (_, reply) = asked.next().await.expect("a question");

    let result = timeout(Duration::from_secs(60), login)
        .await
        .expect("the server gives up")
        .expect("task");

    assert!(matches!(result, Err(RemoteError::HungUp)));
    assert!(reply.is_abandoned());
}

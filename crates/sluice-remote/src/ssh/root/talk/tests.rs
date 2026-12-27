//! The table of what sudo does and what Sluice does about it, line by line.

use std::sync::Arc;

use super::*;
use crate::{ExecutionPeer, Stop};

const MARKER: &str = "sluice-test";
const PROMPT: &str = "sluice-pw-1";
/// How `sudo` and `sudo-rs` show the prompt they are given.
const ASKS: [&str; 2] = [PROMPT, "[sudo: sluice-pw-1] Password: "];

/// What a conversation came to, what sudo got and how it was ended.
struct Outcome {
    /// The result as it is written out, because errors are not compared.
    result: String,
    sent: Vec<u8>,
    stops: Vec<Stop>,
}

/// A sudo that writes `says` to its error output, one piece after another.
async fn talk(says: &[&str], word: &RootWord) -> Outcome {
    let (execution, mut peer) = Execution::pair();
    for text in says {
        say(&peer, text).await;
    }
    let listener = Listener::new(PROMPT.to_owned());
    let result = converse(execution, listener, MARKER, word).await.map(drop);
    let result = format!("{result:?}");
    let sent = std::iter::from_fn(|| peer.input.try_recv().ok());
    let sent = sent.flatten().collect();
    let stops = std::iter::from_fn(|| peer.stops.try_recv().ok()).collect();
    Outcome {
        result,
        sent,
        stops,
    }
}

fn error(error: RemoteError) -> String {
    format!("{:?}", Err::<(), _>(error))
}

async fn say(peer: &ExecutionPeer, text: &str) {
    let event = ExecutionEvent::Output {
        bytes: text.as_bytes().to_vec(),
        error: true,
    };
    peer.events.send(event).await.unwrap();
}

fn known(password: &str) -> Arc<RootWord> {
    let word = Arc::new(RootWord::default());
    assert!(word.keep(Some(password.into())));
    word
}

fn ready() -> String {
    format!("{MARKER}\n")
}

#[tokio::test(start_paused = true)]
async fn a_sudo_that_wants_no_password_never_gets_one() {
    let outcome = talk(&[&ready()], &known("secret")).await;

    assert_eq!(outcome.result, "Ok(())");
    assert_eq!(outcome.sent, b"");
}

#[tokio::test(start_paused = true)]
async fn the_known_password_answers_the_first_question() {
    for asks in ASKS {
        let outcome = talk(&[asks, &ready()], &known("secret")).await;

        assert_eq!(outcome.result, "Ok(())", "{asks}");
        assert_eq!(outcome.sent, b"secret\n", "{asks}");
    }
}

#[tokio::test(start_paused = true)]
async fn without_a_password_sudo_is_killed_and_the_user_asked() {
    for asks in ASKS {
        let outcome = talk(&[asks], &RootWord::default()).await;

        let asked = RemoteError::NeedsRootPassword { rejected: false };
        assert_eq!(outcome.result, error(asked), "{asks}");
        assert_eq!(outcome.sent, b"");
        assert_eq!(outcome.stops, [Stop::Kill]);
    }
}

#[tokio::test(start_paused = true)]
async fn a_second_question_forgets_the_password_and_never_tries_twice() {
    let again = [
        "Sorry, try again.\nsluice-pw-1",
        "Authentication failed, try again.\n[sudo: sluice-pw-1] Password: ",
    ];
    for (asks, again) in ASKS.into_iter().zip(again) {
        let word = known("wrong");

        let outcome = talk(&[asks, again], &word).await;

        let asked = RemoteError::NeedsRootPassword { rejected: true };
        assert_eq!(outcome.result, error(asked), "{asks}");
        assert_eq!(outcome.sent, b"wrong\n");
        assert_eq!(outcome.stops, [Stop::Kill]);
        assert!(!word.holds());
    }
}

#[tokio::test(start_paused = true)]
async fn refusals_say_why() {
    let refusals = [
        ("kim is not in the sudoers file.\n", NoRoot::NotAllowed),
        (
            "I'm sorry kim. I'm afraid I can't do that\n",
            NoRoot::NotAllowed,
        ),
        (
            "Sorry, user kim is not allowed to execute '/bin/sh' as root on box.\n",
            NoRoot::NotAllowed,
        ),
        (
            "Sorry, user kim may not run sudo on box.\n",
            NoRoot::NotAllowed,
        ),
        (
            "sudo: sorry, you must have a tty to run sudo\n",
            NoRoot::NeedsTerminal,
        ),
        (
            "sudo: a terminal is required to read the password\n",
            NoRoot::NeedsTerminal,
        ),
        ("sh: 1: exec: sudo: not found\n", NoRoot::Missing),
        ("bash: sudo: command not found\n", NoRoot::Missing),
    ];
    for (says, reason) in refusals {
        let outcome = talk(&[says], &known("secret")).await;

        assert_eq!(outcome.result, error(RemoteError::NoRoot(reason)), "{says}");
        assert_eq!(outcome.sent, b"", "{says}");
    }
}

#[tokio::test(start_paused = true)]
async fn something_unknown_is_given_up_after_a_while() {
    let outcome = talk(&["Place your finger on the reader.\n"], &known("secret")).await;

    let unanswered = RemoteError::NoRoot(NoRoot::Unanswered);
    assert_eq!(outcome.result, error(unanswered));
    assert_eq!(outcome.stops, [Stop::Kill]);
}

#[test]
fn a_prompt_in_pieces_is_still_one_question() {
    let mut listener = Listener::new(PROMPT.to_owned());

    assert_eq!(listener.hear(b"We trust you.\nsluice-"), Step::Wait);
    assert_eq!(listener.hear(b"pw-1"), Step::Answer);
    assert_eq!(listener.hear(b"\n"), Step::Wait);
}

#[test]
fn login_shells_read_the_script_as_it_is() {
    assert!(!LAUNCH.contains(['\'', '\\', '!', '\n']), "{LAUNCH}");
}

use super::*;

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

use super::*;

fn texts(log: &LogBuffer, filter: &LogFilter) -> Vec<String> {
    (log.first()..log.end())
        .filter_map(|number| log.row(number))
        .filter(|row| filter.shows(row))
        .map(|row| row.text.to_owned())
        .collect()
}

fn all(log: &LogBuffer) -> Vec<String> {
    texts(log, &LogFilter::default())
}

fn only(levels: LevelFilter) -> LogFilter {
    LogFilter {
        levels,
        words: String::new(),
    }
}

#[test]
fn a_line_arrives_once_it_is_whole_however_it_is_cut() {
    let mut log = LogBuffer::default();
    log.push(b"fir", false);
    assert_eq!(log.end(), 0);
    log.push(b"st\nsec", false);
    log.push(b"ond\r\n\nrest", false);
    assert_eq!(all(&log), ["first", "second", ""]);
}

#[test]
fn a_line_without_an_end_does_not_grow_for_ever() {
    let mut log = LogBuffer::default();
    log.push(&vec![b'a'; LONGEST + 1], false);
    assert_eq!(log.end(), 1);
}

#[test]
fn a_trace_has_the_level_of_the_line_it_belongs_to() {
    let mut log = LogBuffer::default();
    log.push(
        b"[error] boom\n  at main\n#0 run()\n[info] fine\n  more\n",
        false,
    );
    assert_eq!(
        texts(&log, &only(LevelFilter::Errors)),
        ["[error] boom", "  at main", "#0 run()"]
    );
    assert_eq!(texts(&log, &only(LevelFilter::Problems)).len(), 3);
}

#[test]
fn warnings_come_with_the_errors_and_words_narrow_it_further() {
    let mut log = LogBuffer::default();
    log.push(b"[warn] disk a\n[error] disk b\nplain\n", false);
    assert_eq!(
        texts(&log, &only(LevelFilter::Problems)),
        ["[warn] disk a", "[error] disk b"]
    );
    let filter = LogFilter {
        levels: LevelFilter::Problems,
        words: "B DISK".into(),
    };
    assert_eq!(texts(&log, &filter), ["[error] disk b"]);
}

#[test]
fn notes_stand_between_the_lines_and_leave_with_any_filter() {
    let mut log = LogBuffer::default();
    log.push(b"one\n", false);
    log.push(
        b"tail: x has been replaced; following end of new file\n",
        true,
    );
    assert_eq!(log.last_note(), Some(&TailNote::Replaced));
    log.push(b"two\n", false);

    assert_eq!(all(&log).len(), 3);
    assert_eq!(log.last_note(), None);
    let filter = LogFilter {
        levels: LevelFilter::All,
        words: "o".into(),
    };
    assert_eq!(texts(&log, &filter), ["one", "two"]);
}

#[test]
fn a_note_that_is_said_again_is_said_once() {
    let mut log = LogBuffer::default();
    let gone = b"tail: x has been renamed or deleted: No such file or directory\n";
    for _ in 0..3 {
        log.push(gone, true);
    }
    assert_eq!(log.end(), 1);
    assert!(!log.has_lines());

    // What the script says and then `tail` about the same file is one note.
    let mut log = LogBuffer::default();
    log.push(b"sluice-missing\n", true);
    log.push(b"tail: can't open 'x': No such file or directory\n", true);
    assert_eq!(log.end(), 1);
}

#[test]
fn the_oldest_lines_make_room_and_the_numbers_go_on() {
    let mut log = LogBuffer::default();
    log.push(b"[error] first\n", false);
    for number in 1..10_005 {
        log.push(format!("line {number}\n").as_bytes(), false);
    }
    assert_eq!((log.first(), log.end()), (5, 10_005));
    assert_eq!(log.row(4), None);
    assert_eq!(log.row(5).map(|row| row.text), Some("line 5"));
    assert_eq!(
        texts(&log, &only(LevelFilter::Errors)),
        Vec::<String>::new()
    );
}

#[test]
fn what_a_server_writes_cannot_act_on_the_screen() {
    let mut log = LogBuffer::default();
    log.push(b"\x1b[31mred\x1b[0m\x07\n", false);
    assert_eq!(all(&log), ["red"]);
}

use super::*;

fn after(pieces: &[&[u8]]) -> Output {
    let mut output = Output::default();
    for piece in pieces {
        output.push(piece, false);
    }
    output
}

#[test]
fn lines_end_at_line_breaks_and_the_last_one_shows_at_once() {
    let output = after(&[b"one\n\ntwo\r\nthr", b"ee"]);
    assert_eq!(output.text(), "one\n\ntwo\nthree");
}

#[test]
fn a_letter_split_between_pieces_stays_whole() {
    let euro = "Preis: 5 €\n".as_bytes();
    for cut in 0..euro.len() {
        let (first, rest) = euro.split_at(cut);
        assert_eq!(after(&[first, rest]).text(), "Preis: 5 €", "cut at {cut}");
    }
}

#[test]
fn bytes_that_are_no_text_show_as_a_sign_for_that() {
    assert_eq!(after(&[b"a\xffb\xe2\x82"]).text(), "a\u{fffd}b");
    assert_eq!(after(&[b"a\xe2\x82", b"b"]).text(), "a\u{fffd}b");
}

#[test]
fn colors_titles_and_cursor_movements_are_left_out() {
    let output = after(&[
        b"\x1b[1;32mgreen\x1b[0m ",
        b"\x1b]0;title\x07\x1b]8;;http://x\x1b\\link",
        b"\x1b(B\x1b=\x07\x08!\x1b[2",
        b"K.",
    ]);
    assert_eq!(output.text(), "green link!.");
}

#[test]
fn a_broken_sequence_ends_with_its_line() {
    assert_eq!(after(&[b"a\x1b]0;never ended\nb"]).text(), "a\nb");
}

#[test]
fn text_cannot_be_turned_around() {
    assert_eq!(after(&["a\u{202e}b\u{200b}c".as_bytes()]).text(), "abc");
}

#[test]
fn a_carriage_return_starts_the_line_over() {
    let output = after(&[b"10 %\r", b"55 %\r100 %\ndone"]);
    assert_eq!(output.text(), "100 %\ndone");
}

#[test]
fn tabs_reach_the_next_stop() {
    assert_eq!(after(&[b"ab\tc"]).text(), "ab      c");
}

#[test]
fn a_line_without_an_end_is_cut() {
    let endless = vec![b'x'; MAX_LETTERS * 3];
    let output = after(&[&endless, &endless, b"\nnext"]);
    let first = output.line(0).unwrap().text.chars().count();
    assert_eq!(first, MAX_LETTERS + 1);
    assert_eq!(output.line(1).unwrap().text, "next");
}

#[test]
fn only_the_newest_lines_are_kept() {
    let mut output = Output::default();
    output.push(b"open", true);
    for number in 0..MAX_LINES + 5 {
        output.push(format!("{number}\n").as_bytes(), false);
    }
    // The line that was thrown away begins anew.
    output.push(b" more\n", true);

    assert_eq!(output.len(), MAX_LINES);
    assert_eq!(output.dropped(), 7);
    assert_eq!(output.line(0).unwrap().text, "6");
    assert_eq!(output.line(MAX_LINES - 1).unwrap().text, " more");
}

#[test]
fn error_output_is_marked_and_each_stream_keeps_its_line() {
    let mut output = Output::default();
    output.push(b"work", false);
    output.push(b"warn\n", true);
    output.push(b"ing\n", false);

    let lines: Vec<_> = (0..output.len())
        .filter_map(|index| output.line(index))
        .map(|line| (line.text.as_str(), line.error))
        .collect();
    assert_eq!(lines, [("working", false), ("warn", true)]);
}

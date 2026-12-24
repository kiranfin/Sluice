use super::*;

const ENCODINGS: [Encoding; 5] = [
    Encoding::Utf8,
    Encoding::Utf8Bom,
    Encoding::Utf16Le,
    Encoding::Utf16Be,
    Encoding::Windows1252,
];

/// Contents with every way lines can end, and what that way is read as.
const LINES: [(&str, LineEnding); 9] = [
    ("", LineEnding::Lf),
    ("eine Zeile ohne Ende", LineEnding::Lf),
    ("a\nb\n", LineEnding::Lf),
    ("alt\rMac\r", LineEnding::Lf),
    ("a\r\nb\r\n", LineEnding::Crlf),
    ("a\rb\r\nc", LineEnding::Crlf),
    ("a\r\nb\n", LineEnding::Mixed),
    ("a\nb\r\n", LineEnding::Mixed),
    ("a\r\r\nb\r\n", LineEnding::Mixed),
];

/// The bytes of `text` as a file in `encoding`, written by nothing that is tested here.
fn file(encoding: Encoding, text: &str) -> Vec<u8> {
    let units = text.encode_utf16();
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [b"\xEF\xBB\xBF", text.as_bytes()].concat(),
        Encoding::Utf16Le => [0xFF, 0xFE]
            .into_iter()
            .chain(units.flat_map(u16::to_le_bytes))
            .collect(),
        Encoding::Utf16Be => [0xFE, 0xFF]
            .into_iter()
            .chain(units.flat_map(u16::to_be_bytes))
            .collect(),
        // Only characters below 256 are used with it, and a last byte no UTF-8 has.
        Encoding::Windows1252 => text.chars().map(|c| u8::try_from(c).unwrap()).collect(),
    }
}

#[test]
fn reading_and_writing_gives_the_same_bytes() {
    for encoding in ENCODINGS {
        for (lines, line_ending) in LINES {
            // The umlaut makes the Windows-1252 bytes something UTF-8 cannot be.
            let bytes = file(encoding, &format!("{lines}\u{E4}"));
            let read = TextFile::decode(&bytes).unwrap();
            let format = TextFormat {
                encoding,
                line_ending,
            };
            assert_eq!(read.format, format, "{lines:?}");
            assert_eq!(read.format.encode(&read.text), Ok(bytes), "{lines:?}");
        }
    }
}

#[test]
fn a_file_with_line_feeds_and_returns_is_edited_with_line_feeds_alone() {
    let read = TextFile::decode(b"a\r\nb\r\n").unwrap();
    assert_eq!(read.text, "a\nb\n");
    assert_eq!(
        read.format.encode("a\nneu\nb\n"),
        Ok(b"a\r\nneu\r\nb\r\n".to_vec())
    );
}

#[test]
fn pasted_line_ends_become_those_of_the_file() {
    let pasted = "a\nb\r\nc";
    let written = |line_ending| {
        let format = TextFormat {
            encoding: Encoding::Utf8,
            line_ending,
        };
        format.encode(pasted).unwrap()
    };
    assert_eq!(written(LineEnding::Lf), b"a\nb\nc");
    assert_eq!(written(LineEnding::Crlf), b"a\r\nb\r\nc");
    assert_eq!(written(LineEnding::Mixed), pasted.as_bytes());
}

#[test]
fn every_byte_of_windows_1252_comes_back() {
    let bytes: Vec<u8> = (1..=255).collect();
    let read = TextFile::decode(&bytes).unwrap();
    assert_eq!(read.format.encoding, Encoding::Windows1252);
    assert_eq!(read.format.encode(&read.text), Ok(bytes));
}

#[test]
fn windows_1252_reads_its_own_signs() {
    let read = TextFile::decode(b"\x80 \x93a\x94 \xFC").unwrap();
    assert_eq!(read.text, "\u{20AC} \u{201C}a\u{201D} \u{FC}");
}

#[test]
fn characters_windows_1252_lacks_are_named_once() {
    let format = TextFormat {
        encoding: Encoding::Windows1252,
        line_ending: LineEnding::Lf,
    };
    let missing = Unmappable(vec!['\u{2713}', '\u{1F600}', '\u{80}']);
    assert_eq!(
        format.encode("\u{E4} \u{2713}\u{2713} \u{1F600} \u{80}"),
        Err(missing)
    );
}

#[test]
fn a_zero_byte_near_the_start_is_not_text() {
    assert_eq!(TextFile::decode(b"PK\x03\x04\0\0"), None);
    assert_eq!(TextFile::decode(b"\xEF\xBB\xBFa\0"), None);
    let late = [vec![b'a'; PROBED], vec![0]].concat();
    assert!(TextFile::decode(&late).is_some());
}

#[test]
fn broken_utf_16_is_not_text() {
    assert_eq!(TextFile::decode(b"\xFF\xFEa"), None);
    assert_eq!(TextFile::decode(b"\xFF\xFE\x00\xD8"), None);
}

#[test]
fn a_mark_in_front_of_other_bytes_does_not_make_them_utf_8() {
    let bytes = b"\xEF\xBB\xBF\xFC";
    let read = TextFile::decode(bytes).unwrap();
    assert_eq!(read.format.encoding, Encoding::Windows1252);
    assert_eq!(read.format.encode(&read.text), Ok(bytes.to_vec()));
}

#[test]
fn the_size_decides_how_a_file_is_opened() {
    let cases = [
        (0, Opening::Colored),
        (1024 * 1024, Opening::Colored),
        (1024 * 1024 + 1, Opening::Plain),
        (10 * 1024 * 1024, Opening::Plain),
        (10 * 1024 * 1024 + 1, Opening::Refused),
    ];
    for (bytes, opening) in cases {
        assert_eq!(Opening::of(bytes), opening, "{bytes}");
    }
}

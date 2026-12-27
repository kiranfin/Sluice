use sluice_core::IgnoreRules;

use super::*;

fn question(look_in: LookIn) -> SearchQuestion {
    SearchQuestion {
        text: "x".into(),
        look_in,
        case_matters: false,
        left_out: IgnoreRules::default(),
    }
}

fn name(path: &str, kind: EntryKind) -> SearchHit {
    SearchHit::Name {
        path: RemotePath::parse(path),
        kind,
    }
}

fn line(path: &str, number: u64, line: &str) -> SearchHit {
    SearchHit::Line {
        path: RemotePath::parse(path),
        number,
        line: line.into(),
    }
}

/// Everything found in the output, fed in pieces of `size` bytes.
fn read(look_in: LookIn, output: &[u8], size: usize) -> Vec<SearchHit> {
    let question = question(look_in);
    let mut reading = Output::new(look_in);
    let pieces = output.chunks(size);
    let mut hits: Vec<SearchHit> = pieces
        .flat_map(|piece| reading.take(piece, &question))
        .collect();
    hits.extend(reading.finish());
    hits
}

#[test]
fn a_folder_comes_twice_and_hostile_names_stay_whole() {
    let output = b"/a/x\nnew\0/a/x dir\0/a/x dir\0//x'\"; rm\0";
    for size in [1, 3, 100] {
        assert_eq!(
            read(LookIn::Names, output, size),
            [
                name("/a/x\nnew", EntryKind::File),
                name("/a/x dir", EntryKind::Folder),
                name("/x'\"; rm", EntryKind::File),
            ]
        );
    }
    assert_eq!(read(LookIn::Names, b"", 1), []);
}

#[test]
fn lines_follow_the_path_of_their_file() {
    let output = b"/a/b\n:c\x007:x = 1:2\n/a/d\x0012:x\r\n/broken\0no number\n/a/e\x001:x\n";
    for size in [1, 4, 100] {
        assert_eq!(
            read(LookIn::Contents, output, size),
            [
                line("/a/b\n:c", 7, "x = 1:2"),
                line("/a/d", 12, "x"),
                line("/a/e", 1, "x"),
            ]
        );
    }
}

#[test]
fn an_endless_line_is_not_kept() {
    let mut output = b"/a\x003:".to_vec();
    output.resize(100_000, b'y');
    output.push(b'\n');
    let hits = read(LookIn::Contents, &output, 4096);
    assert!(matches!(&hits[..], [SearchHit::Line { line, .. }] if line.len() <= 300));
}

#[test]
fn only_folders_that_refuse_are_counted() {
    let mut reading = Output::new(LookIn::Names);
    reading.errors("find: ‘/a’: Permission denied\nfind: /b: Permiss".as_bytes());
    reading.errors(b"ion denied\ngrep: /c: Permission denied\nfind: /d: No such file\n");
    assert_eq!(reading.refused(), 2);
}

//! What `tail` says while it follows a file, in the words of GNU and of `BusyBox` with the
//! locale `C`. It comes from a server, so anything may be in it.

/// Written by the script that follows a file when that file is not there yet.
pub const FOLLOW_MISSING: &str = "sluice-missing";
/// Written by that script when the file may not be read.
pub const FOLLOW_DENIED: &str = "sluice-denied";

/// Something about the followed file that is not one of its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailNote {
    /// The file is not there; it is followed once it is.
    Missing,
    /// The file may not be read.
    Denied,
    /// Another file has taken its place, which is followed now.
    Replaced,
    /// The file that was not there has come.
    Appeared,
    /// The file has been moved away or deleted.
    Gone,
    /// The file became shorter and is read from its start again.
    Truncated,
    /// Anything else, as it was written; to compare, not to show.
    Other(String),
    /// Not from `tail`: Sluice follows the file anew, after which its last lines come once
    /// more.
    Again,
}

/// What a line of error output is about.
#[must_use]
pub fn tail_note(line: &str) -> TailNote {
    let line = line.trim_end();
    match line {
        FOLLOW_MISSING => return TailNote::Missing,
        FOLLOW_DENIED => return TailNote::Denied,
        _ => {}
    }
    let other = || TailNote::Other(line.to_owned());
    if !line.starts_with("tail: ") {
        return other();
    }
    // The name of the file is in the line too, so what counts is how it ends.
    if line.ends_with(": Permission denied") {
        TailNote::Denied
    } else if line.ends_with(": No such file or directory") {
        let at_start = line.contains("cannot open") || line.contains("can't open");
        let renamed = line.contains("renamed or deleted") || line.contains("inaccessible");
        if at_start && !renamed {
            TailNote::Missing
        } else {
            TailNote::Gone
        }
    } else if line.ends_with("of new file") || line.ends_with("following new file") {
        if line.contains("has appeared;") {
            TailNote::Appeared
        } else {
            TailNote::Replaced
        }
    } else if line.ends_with(": file truncated") {
        TailNote::Truncated
    } else {
        other()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_gnu_tail_says_is_understood() {
        let cases = [
            (
                "tail: cannot open '/tmp/nope' for reading: No such file or directory",
                TailNote::Missing,
            ),
            (
                "tail: cannot open '/tmp/root.log' for reading: Permission denied",
                TailNote::Denied,
            ),
            (
                "tail: '/tmp/q.log' has been replaced;  following new file",
                TailNote::Replaced,
            ),
            (
                "tail: '/tmp/q.log' has become inaccessible: No such file or directory",
                TailNote::Gone,
            ),
            (
                "tail: '/tmp/q.log' has appeared;  following new file",
                TailNote::Appeared,
            ),
            ("tail: /tmp/q.log: file truncated", TailNote::Truncated),
        ];
        for (line, note) in cases {
            assert_eq!(tail_note(line), note, "{line}");
        }
    }

    #[test]
    fn what_busybox_tail_says_is_understood() {
        let cases = [
            (
                "tail: can't open '/tmp/nope': No such file or directory",
                TailNote::Missing,
            ),
            (
                "tail: q.log has been replaced; following end of new file",
                TailNote::Replaced,
            ),
            (
                "tail: q.log has been renamed or deleted: No such file or directory",
                TailNote::Gone,
            ),
            (
                "tail: q.log has appeared; following end of new file",
                TailNote::Appeared,
            ),
        ];
        for (line, note) in cases {
            assert_eq!(tail_note(line), note, "{line}");
        }
    }

    #[test]
    fn the_words_of_the_script_and_anything_else_are_told_apart() {
        assert_eq!(tail_note("sluice-missing\n"), TailNote::Missing);
        assert_eq!(tail_note("sluice-denied"), TailNote::Denied);
        for line in ["sh: tail: not found", "tail: something new"] {
            assert_eq!(tail_note(line), TailNote::Other(line.to_owned()));
        }
    }
}

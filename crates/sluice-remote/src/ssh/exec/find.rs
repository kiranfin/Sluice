//! The scripts of the search. One `find` walks for names and contents alike, so that the same
//! folders are left out. It does not follow links, only a folder that is searched through a
//! link to it. Both say what they find on the output, see [`crate::search`].
//!
//! They end once their input closes, together with everything they started.

use std::sync::Arc;

use sluice_core::{LookIn, RemotePath, SearchQuestion};

use super::Connection;
use crate::{Execution, ExecutionEvent, Finish, RemoteError};

/// Writes the marker and nothing else. A login that only transfers files never does, and it
/// ends at once because its input is closed, which a waiting search would not.
const PROBE: &str = r#"echo "$1"; echo "$1" >&2"#;

/// The start of both scripts. Its second word is the folder. The server's own `find` is
/// needed, and whoever reads the input ends the whole group of processes once it closes.
macro_rules! prelude {
    () => {
        r#"echo "$1"; echo "$1" >&2; LC_ALL=C.UTF-8; export LC_ALL; command -v find >/dev/null || exit 127; exec 3<&0; { cat >/dev/null; kill -s TERM -- -$$ 2>/dev/null || kill $$; } <&3 >/dev/null 2>&1 & exec 3<&-; f=$2; "#
    };
}

/// Turns the words that are left, the ignored names, into what `find` leaves out besides the
/// folders that hold no files.
macro_rules! left_out {
    () => {
        r#"n=$#; while [ $n -gt 0 ]; do x=$1; shift; set -- "$@" -o -iname "$x"; n=$((n-1)); done; "#
    };
}

/// `find` up to what it does with everything that is not left out.
macro_rules! walk {
    () => {
        r#"find -H "$f" -mindepth 1 "(" -path /proc -o -path /sys -o -path /dev "$@" ")" -prune -o "#
    };
}

/// Names, separated by zero bytes, and folders twice in a row. Its words: the folder, the
/// test for a name, its pattern and the ignored names.
const NAMES: &str = concat!(
    prelude!(),
    r#"t=$3; p=$4; shift 4; "#,
    left_out!(),
    "exec ",
    walk!(),
    r#""$t" "$p" -print0 -type d -print0"#
);

/// Lines as `path`, zero byte, `number:line`. Its words: the folder, `-i` or `-F`, three
/// spellings of the text, [`PER_FILE`] and the ignored names. A `grep` without `--null`, the
/// one of `BusyBox`, runs once per file.
const CONTENTS: &str = concat!(
    prelude!(),
    r#"i=$3; a=$4; b=$5; c=$6; g=$7; shift 7; "#,
    left_out!(),
    r#"if echo x | grep --null -e x >/dev/null 2>&1; then "#,
    walk!(),
    r#"-type f -size -20481k -exec grep -H -n -I -F -m 50 --null "$i" -e "$a" -e "$b" -e "$c" -- {} + | cut -b 1-8000; else exec "#,
    walk!(),
    r#"-type f -size -20481k -exec sh -c "$g" sh "$i" "$a" "$b" "$c" {} +; fi"#
);

/// What `BusyBox` runs for a batch of files. A zero byte near its start marks a file as binary,
/// and `head` writes the zero byte after the path, as no word of a script can hold one.
const PER_FILE: &str = r#"i=$1; a=$2; b=$3; c=$4; shift 4; for f do head -c 32768 -- "$f" 2>/dev/null | od -A n -t x1 | grep -q " 00" && continue; grep -n -F -m 50 "$i" -e "$a" -e "$b" -e "$c" -- "$f" | cut -b 1-4000 | while IFS= read -r l; do printf %s "$f"; head -c 1 /dev/zero; printf %s "$l"; echo; done; done"#;

impl Connection {
    /// Whether this login runs commands, asked before a search whose input has to stay open.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened.
    pub(crate) async fn runs_commands(self: Arc<Self>) -> Result<bool, RemoteError> {
        let mut probe = self.script(PROBE, &[]).await?;
        probe.input.close();
        while let Some(event) = probe.events.next().await {
            if let ExecutionEvent::Ended(finish) = event {
                return Ok(finish != Finish::NoCommands);
            }
        }
        Ok(false)
    }

    /// Looks through `folder` and everything below it. The execution ends once its input is
    /// closed.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or the question cannot be written safely.
    pub(crate) async fn find(
        self: Arc<Self>,
        folder: &RemotePath,
        question: &SearchQuestion,
    ) -> Result<Execution, RemoteError> {
        let (script, words) = asked(folder, question);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        self.script(script, &words).await
    }
}

/// The script for the question and its words.
fn asked(folder: &RemotePath, question: &SearchQuestion) -> (&'static str, Vec<String>) {
    let mut words = vec![folder.as_str().to_owned()];
    let script = match question.look_in {
        LookIn::Names => {
            let test = if question.case_matters {
                "-name"
            } else {
                "-iname"
            };
            words.extend([test.to_owned(), question.find_pattern()]);
            NAMES
        }
        LookIn::Contents => {
            let case = if question.case_matters { "-F" } else { "-i" };
            words.push(case.to_owned());
            words.extend(question.spellings());
            words.push(PER_FILE.to_owned());
            CONTENTS
        }
    };
    words.extend(question.left_out_patterns());
    (script, words)
}

#[cfg(test)]
mod tests {
    use sluice_core::{IgnoreRules, MOST_FILE_BYTES, MOST_HITS_IN_FILE};

    use super::*;

    fn question(look_in: LookIn) -> SearchQuestion {
        SearchQuestion {
            text: "a'b".into(),
            look_in,
            case_matters: false,
            left_out: IgnoreRules::parse(".git"),
        }
    }

    #[test]
    fn login_shells_read_every_script_as_it_is() {
        for script in [PROBE, NAMES, CONTENTS, PER_FILE] {
            assert!(!script.contains(['\'', '\\', '!', '\n']), "{script}");
        }
    }

    #[test]
    fn the_scripts_keep_the_limits_of_the_search() {
        let size = format!("-size -{}k", MOST_FILE_BYTES / 1024 + 1);
        let lines = format!("-m {MOST_HITS_IN_FILE} ");
        assert!(CONTENTS.contains(&size));
        assert!(CONTENTS.contains(&lines) && PER_FILE.contains(&lines));
    }

    #[test]
    fn the_folder_the_text_and_the_ignored_names_are_words() {
        let folder = RemotePath::parse("/srv/a b");
        let (_, words) = asked(&folder, &question(LookIn::Names));
        assert_eq!(words, ["/srv/a b", "-iname", "*a'b*", ".git"]);
        let (_, words) = asked(&folder, &question(LookIn::Contents));
        assert_eq!(words[1..5], ["-i", "a'b", "A'B", "A'b"]);
        assert_eq!(words.last().map(String::as_str), Some(".git"));
    }
}

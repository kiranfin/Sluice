//! Fixed scripts of Sluice. `sh` runs them without the login shell, so that no shell reads
//! them its own way, and values reach them as words, never as part of their text. Like the
//! script of the commands they hold no quote, backslash or exclamation mark and no line
//! break.
//!
//! Each writes its first word, the marker, to both outputs before anything else.

use std::{sync::Arc, time::Duration};

use sluice_core::{RemotePath, shell_quote};

use super::{Connection, State, new_marker, unwritable};
use crate::{Execution, RemoteError};

/// Follows a file, its second word. It says when the file is not there or may not be read,
/// writes the last lines and then what is added, and ends once its input closes, so that no
/// `tail` stays behind on a quiet file: `tail` takes over the process of the script, which
/// a second one kills when nothing more can be read.
pub(in crate::ssh) const FOLLOW: &str = r#"echo "$1"; echo "$1" >&2; LC_ALL=C; export LC_ALL; if [ -e "$2" ]; then [ -r "$2" ] || { echo sluice-denied >&2; exit 0; }; else echo sluice-missing >&2; fi; exec 3<&0; { cat >/dev/null; kill $$; } <&3 >/dev/null 2>&1 & exec 3<&-; exec tail -n 500 -F -- "$2""#;

/// How long a script may take to start, which includes the login shell reading its files.
const START_WAIT: Duration = Duration::from_secs(15);

impl Connection {
    /// Follows what is added to a file. The execution ends once its input is closed.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or the path cannot be written safely.
    pub async fn follow(self: Arc<Self>, path: &RemotePath) -> Result<Execution, RemoteError> {
        self.script(FOLLOW, &[path.as_str()]).await
    }

    /// Runs one of the scripts of Sluice, whose first word becomes the marker.
    pub(in crate::ssh) async fn script(
        self: Arc<Self>,
        script: &str,
        words: &[&str],
    ) -> Result<Execution, RemoteError> {
        let marker = new_marker();
        let command = command(script, &marker, words).ok_or_else(unwritable)?;
        let state = State::new(&marker).within(START_WAIT);
        self.start(command, state).await
    }
}

/// What is sent to the server, or `None` if a word cannot be written safely.
fn command(script: &str, marker: &str, words: &[&str]) -> Option<String> {
    let mut command = format!("exec sh -c '{script}' sh {marker}");
    for word in words {
        command.push(' ');
        command.push_str(&shell_quote(word)?);
    }
    Some(command)
}

#[cfg(test)]
mod tests {
    use sluice_core::{FOLLOW_DENIED, FOLLOW_MISSING};

    use super::*;

    #[test]
    fn login_shells_read_every_script_as_it_is() {
        assert!(!FOLLOW.contains(['\'', '\\', '!', '\n']), "{FOLLOW}");
    }

    #[test]
    fn a_path_is_one_word_of_the_command() {
        let command = command(FOLLOW, "slu", &["/var/log/a b;rm -rf $HOME"]).unwrap();
        assert!(command.ends_with("sh slu '/var/log/a b;rm -rf $HOME'"));
    }

    #[test]
    fn a_path_with_a_line_break_is_not_sent() {
        assert_eq!(command(FOLLOW, "slu", &["/var/log/a\nb"]), None);
    }

    #[test]
    fn the_words_the_script_says_are_the_ones_that_are_read() {
        assert!(FOLLOW.contains(&format!("echo {FOLLOW_MISSING} >&2")));
        assert!(FOLLOW.contains(&format!("echo {FOLLOW_DENIED} >&2")));
    }
}

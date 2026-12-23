//! Rules for editing a server file on this PC: which program may open it, when it counts as
//! saved and how a copy beside it is named.

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use serde::{Deserialize, Serialize};

/// Endings whose programs only ever show and edit the content. Everything else, scripts and
/// whatever nobody has thought of included, is never handed to Windows to open: a file from
/// a server must not run because somebody wanted to read it.
const PLAIN_TEXT: [&str; 22] = [
    "c",
    "cfg",
    "cnf",
    "conf",
    "cpp",
    "cs",
    "css",
    "go",
    "h",
    "ini",
    "java",
    "json",
    "log",
    "markdown",
    "md",
    "properties",
    "rs",
    "scss",
    "toml",
    "txt",
    "yaml",
    "yml",
];

/// What opens a file for editing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// The editor the user chose.
    Program(PathBuf),
    /// Whatever Windows has for this kind of file.
    Association,
    /// The editor that comes with Windows.
    Notepad,
}

impl Launch {
    /// How the file `name` is opened, with the editor `chosen` in the settings.
    #[must_use]
    pub fn of(name: &str, chosen: Option<&Path>) -> Self {
        if let Some(program) = chosen {
            return Self::Program(program.to_owned());
        }
        let ending = Path::new(name)
            .extension()
            .and_then(|ending| ending.to_str())
            .map(str::to_ascii_lowercase);
        match ending {
            Some(ending) if PLAIN_TEXT.contains(&ending.as_str()) => Self::Association,
            _ => Self::Notepad,
        }
    }
}

/// Size and exact time of the copy on this PC. Finer than a transfer's time stamp, so that
/// two saves within a second are told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileState {
    /// Size in bytes.
    pub size: u64,
    /// Last change.
    pub modified: SystemTime,
}

impl FileState {
    /// The state of the file at `path`, or `None` while there is no file to read, as between
    /// the two steps of some editors' saving.
    #[must_use]
    pub fn read(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok().filter(fs::Metadata::is_file)?;
        Some(Self {
            size: metadata.len(),
            modified: metadata.modified().ok()?,
        })
    }
}

/// Decides when the copy has been saved. An editor may write in several steps, so a change
/// only counts once it has stayed the same from one look to the next.
#[derive(Debug, Clone, Copy)]
pub struct SaveWatch {
    handled: FileState,
    seen: FileState,
}

impl SaveWatch {
    /// Waits for anything different from `handled`.
    #[must_use]
    pub fn new(handled: FileState) -> Self {
        Self {
            handled,
            seen: handled,
        }
    }

    /// Looks again; `true` while there is a finished change that nobody has taken care of.
    pub fn look(&mut self, now: Option<FileState>) -> bool {
        let Some(now) = now else { return false };
        let settled = self.seen == now;
        self.seen = now;
        settled && now != self.handled
    }

    /// The content in this state is being taken care of.
    pub fn handle(&mut self, state: FileState) {
        self.handled = state;
        self.seen = state;
    }
}

/// The name for the user's version beside the file `name`: `nginx (2).conf`.
#[must_use]
pub fn name_beside(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, ending)) if !stem.is_empty() => format!("{stem} ({number}).{ending}"),
        _ => format!("{name} ({number})"),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn a_file_that_windows_would_run_is_never_left_to_the_association() {
        let dangerous = [
            "a.bat",
            "a.cmd",
            "a.ps1",
            "a.js",
            "a.JS",
            "a.vbs",
            "a.exe",
            "a.hta",
            "a.msi",
            "a.reg",
            "a.lnk",
            "a.url",
            "a.py",
            "a.php",
            "a.sh",
            "a.jsx",
            "a.html",
            "a.txt.bat",
            "bat",
            ".bat",
            "a.unheard-of",
        ];
        for name in dangerous {
            assert_eq!(Launch::of(name, None), Launch::Notepad, "{name}");
        }
    }

    #[test]
    fn plain_text_opens_with_what_windows_has_for_it() {
        for name in ["a.txt", "nginx.CONF", "app.config.json", "notes.md"] {
            assert_eq!(Launch::of(name, None), Launch::Association, "{name}");
        }
    }

    #[test]
    fn the_chosen_editor_opens_everything() {
        let editor = Path::new(r"C:\tools\editor.exe");
        for name in ["a.bat", "a.txt"] {
            let launch = Launch::of(name, Some(editor));
            assert_eq!(launch, Launch::Program(editor.to_owned()), "{name}");
        }
    }

    fn state(size: u64, seconds: u64) -> FileState {
        FileState {
            size,
            modified: UNIX_EPOCH + Duration::from_secs(seconds),
        }
    }

    #[test]
    fn a_save_counts_once_the_file_has_stopped_changing() {
        let mut watch = SaveWatch::new(state(10, 1));
        assert!(!watch.look(Some(state(10, 1))), "nothing happened");
        assert!(!watch.look(Some(state(0, 2))), "being written");
        assert!(!watch.look(None), "being replaced");
        assert!(!watch.look(Some(state(12, 2))));
        assert!(watch.look(Some(state(12, 2))));
        assert!(watch.look(Some(state(12, 2))), "until it is taken care of");

        watch.handle(state(12, 2));

        assert!(!watch.look(Some(state(12, 2))));
        assert!(!watch.look(Some(state(12, 3))));
        assert!(watch.look(Some(state(12, 3))), "same size, saved again");
    }

    #[test]
    fn a_copy_beside_a_file_keeps_its_ending() {
        assert_eq!(name_beside("nginx.conf", 2), "nginx (2).conf");
        assert_eq!(name_beside("site.tar.gz", 3), "site.tar (3).gz");
        assert_eq!(name_beside(".env", 2), ".env (2)");
        assert_eq!(name_beside("LICENSE", 2), "LICENSE (2)");
    }
}

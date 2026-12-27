//! How serious a line of a log is, as far as the line itself tells.

/// How serious a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Something failed.
    Error,
    /// Something to look at.
    Warning,
    /// What happened.
    Info,
    /// Details for whoever builds the program.
    Debug,
}

/// How many words and letters at the start of a line may name its level. Behind them the
/// same words are only part of a message.
const WORDS: usize = 12;
const LETTERS: usize = 120;

/// How a line starts that goes on with what the line before began, as in a stack trace.
const GOES_ON: [&str; 6] = [
    " ",
    "Stack trace:",
    "[stacktrace]",
    "[previous exception]",
    "Caused by:",
    "\"}",
];

/// The level a line names itself, `None` if it names none.
#[must_use]
pub fn log_level(line: &str) -> Option<LogLevel> {
    // A request may have any of the words in its address; its status tells how it went.
    if let Some(status) = access_status(line) {
        return match status / 100 {
            5 => Some(LogLevel::Error),
            4 => Some(LogLevel::Warning),
            _ => None,
        };
    }
    if let Some(level) = json_level(line) {
        return Some(level);
    }
    let end = line.char_indices().nth(LETTERS).map_or(line.len(), |x| x.0);
    let words = line[..end].split(|c: char| !c.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .take(WORDS)
        .find_map(level_word)
}

/// Whether a line belongs to the one before and therefore has its level.
#[must_use]
pub fn goes_on(line: &str) -> bool {
    let numbered = line
        .strip_prefix('#')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    numbered || GOES_ON.iter().any(|start| line.starts_with(start))
}

fn level_word(word: &str) -> Option<LogLevel> {
    // "Failed" with a capital is how systemd and sshd say so; "failed" is just prose.
    if word == "Failed" {
        return Some(LogLevel::Error);
    }
    let level = match word.to_ascii_lowercase().as_str() {
        "error" | "err" | "crit" | "critical" | "alert" | "emerg" | "emergency" | "fatal"
        | "panic" => LogLevel::Error,
        "warn" | "warning" => LogLevel::Warning,
        "info" | "notice" => LogLevel::Info,
        "debug" | "trace" => LogLevel::Debug,
        _ => return None,
    };
    Some(level)
}

/// The status of a request in an access log: the number after the quoted request, which
/// comes after the time in brackets.
fn access_status(line: &str) -> Option<u16> {
    let request = &line[line.find("] \"")? + 3..];
    let after = &request[request.find("\" ")? + 2..];
    let status = after.split(' ').next()?;
    let three = status.len() == 3 && status.bytes().all(|b| b.is_ascii_digit());
    three.then(|| status.parse().ok()).flatten()
}

/// The level of a line in JSON.
fn json_level(line: &str) -> Option<LogLevel> {
    if !line.starts_with('{') {
        return None;
    }
    ["\"level\"", "\"severity\""].iter().find_map(|key| {
        let after = &line[line.find(key)? + key.len()..];
        let value = after.trim_start().strip_prefix(':')?.trim_start();
        let (word, _) = value.strip_prefix('"')?.split_once('"')?;
        level_word(word)
    })
}

#[cfg(test)]
mod tests;

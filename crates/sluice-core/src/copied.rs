//! What is put on the clipboard: paths, and the command that fetches a file from a server.
//! Both may be pasted into a shell, and names come from the server, so they are not trusted.

use crate::{Login, Protocol, RemotePath, ServerProfile};

/// Every character `PowerShell` ends a text in single quotes with. Doubled, it stands for
/// itself.
const QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];

/// The `paths`, one per line, or `None` if one holds a control character. Such a name could
/// add a line of its own to what is pasted.
#[must_use]
pub fn path_lines(paths: &[String]) -> Option<String> {
    let safe = !paths.iter().any(|path| path.contains(char::is_control));
    safe.then(|| paths.join("\n"))
}

/// `text` as one word of `PowerShell`, in which nothing is run or filled in.
fn quoted(text: &str) -> String {
    let mut word = String::from("'");
    for character in text.chars() {
        if QUOTES.contains(&character) {
            word.push(character);
        }
        word.push(character);
    }
    word.push('\'');
    word
}

/// `path` so that scp takes it literally. It reads `*`, `?` and `[` as a pattern, and on
/// Windows a backslash cannot switch that off, because it is taken for a slash.
fn literal(path: &str) -> String {
    let mut pattern = String::new();
    for character in path.chars() {
        match character {
            '*' | '?' | '[' => pattern.extend(['[', character, ']']),
            other => pattern.push(other),
        }
    }
    pattern
}

/// Whether a shell takes `text` for what it is. scp hands the names of a way through jump
/// hosts to one.
fn plain(text: &str) -> bool {
    let harmless = |c: char| c.is_alphanumeric() || ".-_:".contains(c);
    !text.starts_with('-') && text.chars().all(harmless)
}

/// An IPv6 address in the brackets that keep its colons apart from the port.
fn bracketed(host: &str) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_owned()
    }
}

/// `user@host:port` of one server, if each part is [`plain`].
fn hop(server: &ServerProfile) -> Option<String> {
    let host = server.host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() || !plain(host) || !plain(&server.user) {
        return None;
    }
    let at = if server.user.is_empty() { "" } else { "@" };
    let port = if server.port == Protocol::Sftp.default_port() {
        String::new()
    } else {
        format!(":{}", server.port)
    };
    Some(format!("{}{at}{}{port}", server.user, bracketed(host)))
}

/// The command for `PowerShell` that copies `path` from the end of `way`, which starts at the
/// first jump host, into the folder it runs in. `None` if that server does not speak SFTP,
/// or if a name cannot be written safely: a control character, a double quote, which
/// `PowerShell` hands on wrongly, a backslash in the path, which scp on Windows takes for a
/// slash, and behind jump hosts anything a shell would read into a host or user.
#[must_use]
pub fn scp_command(way: &[&ServerProfile], path: &RemotePath, folder: bool) -> Option<String> {
    let (server, jumps) = way.split_last()?;
    let unwritable = |text: &str| text.contains(|c: char| c.is_control() || c == '"');
    let target = [server.host.as_str(), server.user.as_str(), path.as_str()];
    if server.protocol != Protocol::Sftp
        || path.as_str().contains('\\')
        || target.into_iter().any(unwritable)
    {
        return None;
    }
    // Without `-s` an old scp would hand the path to a shell on the server.
    let mut words = vec!["scp".to_owned(), "-s".to_owned()];
    if server.port != Protocol::Sftp.default_port() {
        words.extend(["-P".to_owned(), server.port.to_string()]);
    }
    if let Login::KeyFile { path } = &server.login {
        words.extend(["-i".to_owned(), quoted(&path.display().to_string())]);
    }
    if !jumps.is_empty() {
        hop(server)?;
        let through: Option<Vec<String>> = jumps.iter().map(|jump| hop(jump)).collect();
        words.extend(["-J".to_owned(), quoted(&through?.join(","))]);
    }
    if folder {
        words.push("-r".to_owned());
    }
    let host = bracketed(&server.host);
    let at = if server.user.is_empty() { "" } else { "@" };
    let source = format!("{}{at}{host}:{}", server.user, literal(path.as_str()));
    words.extend(["--".to_owned(), quoted(&source), ".".to_owned()]);
    Some(words.join(" "))
}

#[cfg(test)]
mod tests;

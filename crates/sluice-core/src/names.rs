//! Which names a file may have. Names from a server are untrusted: one that Windows reads
//! as something else than a plain file in the chosen folder is never written.

/// Characters Windows gives a meaning of their own, separators and stream colons included.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
/// Names Windows reserves for devices, with or without an extension.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
/// Device names followed by a digit.
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

/// Why a name cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    /// Nothing was given.
    Empty,
    /// It holds a character that is not allowed.
    Characters,
    /// It means a folder or a device.
    Reserved,
    /// Windows would silently drop its end.
    Trailing,
}

/// Checks that `name` is a plain name that stays in its folder.
///
/// # Errors
///
/// Says what is wrong with it.
pub fn check_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if name == "." || name == ".." || is_device(name) {
        return Err(NameError::Reserved);
    }
    if name.contains(FORBIDDEN) || name.chars().any(char::is_control) {
        return Err(NameError::Characters);
    }
    if name.ends_with(['.', ' ']) {
        return Err(NameError::Trailing);
    }
    Ok(())
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_lowercase();
    if DEVICES.contains(&stem.as_str()) {
        return true;
    }
    NUMBERED_DEVICES.iter().any(|device| {
        stem.strip_prefix(device).is_some_and(|number| {
            let mut digits = number.chars();
            // Windows counts the raised digits as digits here too.
            let digit = matches!(digits.next(), Some('1'..='9' | '¹' | '²' | '³'));
            digit && digits.next().is_none()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_names_pass() {
        for name in ["index.html", ".htaccess", "Über uns.txt", "com", "console"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn hostile_names_are_refused() {
        let hostile = [
            "",
            ".",
            "..",
            "a/b",
            r"a\b",
            r"..\..\boot.ini",
            "C:",
            "file.txt:stream",
            "what?",
            "a\nb",
            "CON",
            "nul.txt",
            "Com1.log",
            "lpt9",
            "CONIN$",
            "conout$.txt",
            "COM¹",
            "com².log",
            "LPT³",
            "trailing.",
            "trailing ",
            "...",
        ];
        for name in hostile {
            assert!(check_name(name).is_err(), "{name:?}");
        }
    }
}

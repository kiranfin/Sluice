//! What a server asks while logging in: which question the known password answers, and how
//! the server's words are shown.

/// The longest introduction of a server that is shown, in characters and in lines.
const MESSAGE_CHARS: usize = 1000;
const MESSAGE_LINES: usize = 20;
/// The longest label of a field.
const PROMPT_CHARS: usize = 200;

/// Whether `prompt` plainly asks for the password of `user`. Anything unknown does not, so
/// that a password never goes where a code is expected.
#[must_use]
pub fn asks_for_password(prompt: &str, user: &str) -> bool {
    let asked = prompt
        .trim()
        .trim_end_matches(':')
        .trim_end()
        .to_lowercase();
    let user = user.to_lowercase();
    let own = |name: &str| {
        let rest = name.strip_prefix(&user);
        rest.is_some_and(|host| host.is_empty() || host.starts_with('@'))
    };
    matches!(asked.as_str(), "password" | "passwort" | "kennwort")
        || asked.strip_prefix("password for ").is_some_and(own)
        || asked.strip_suffix("'s password").is_some_and(own)
}

/// A prompt of several lines as what it says first and the question in its last line. Some
/// servers put their whole menu into the prompt.
#[must_use]
pub fn split_prompt(prompt: &str) -> (&str, &str) {
    let prompt = prompt.trim_end();
    prompt.rsplit_once('\n').unwrap_or(("", prompt))
}

/// Whether a character may be shown: nothing that moves the cursor or turns text around.
pub(crate) fn shown(character: char) -> bool {
    let invisible = matches!(
        character,
        '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}'
    );
    !character.is_control() && !invisible
}

/// The introduction a server sends before its questions, fit to be shown: a few lines of
/// limited length. A server is not trusted with more.
#[must_use]
pub fn server_message(text: &str) -> String {
    let lines = text.lines().map(|line| {
        let line: String = line.chars().filter(|&character| shown(character)).collect();
        line.trim_end().to_owned()
    });
    let lines: Vec<String> = lines.take(MESSAGE_LINES).collect();
    lines
        .join("\n")
        .trim()
        .chars()
        .take(MESSAGE_CHARS)
        .collect()
}

/// One question of a server, as the label of a field: a single line of limited length.
#[must_use]
pub fn server_prompt(text: &str) -> String {
    let spaced = text.replace(['\n', '\t'], " ");
    let line: String = spaced
        .chars()
        .filter(|&character| shown(character))
        .collect();
    line.trim().chars().take(PROMPT_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_question_for_the_password_takes_it() {
        let asks = [
            "Password:",
            "Password: ",
            "password",
            "Passwort: ",
            "Kennwort:",
            "Password for deploy@web.test:",
            "deploy@web.test's password:",
            "Deploy's password: ",
        ];
        for prompt in asks {
            assert!(asks_for_password(prompt, "deploy"), "{prompt}");
        }
    }

    #[test]
    fn codes_and_the_unknown_never_get_the_password() {
        let others = [
            "Verification code:",
            "Passcode:",
            "One-time password (OATH) for `deploy`:",
            "Password + token:",
            "New password:",
            "Password for root@web.test:",
            "deployer's password:",
            "Passphrase:",
            "",
        ];
        for prompt in others {
            assert!(!asks_for_password(prompt, "deploy"), "{prompt}");
        }
    }

    #[test]
    fn only_the_last_line_of_a_prompt_is_the_question() {
        let menu = "Pick one:\n 1. Push\nPasscode: ";
        assert_eq!(split_prompt(menu), ("Pick one:\n 1. Push", "Passcode:"));
        assert_eq!(split_prompt("Password: "), ("", "Password:"));
    }

    #[test]
    fn the_words_of_a_server_cannot_dress_up() {
        assert_eq!(server_prompt("Co\u{1b}[2Jde:\r\n "), "Co[2Jde:");
        assert_eq!(server_prompt("a\u{202e}b\u{200b}c"), "abc");
        assert_eq!(
            server_message("\nMenu\n 1. Push \u{7}\n\n"),
            "Menu\n 1. Push"
        );
        assert_eq!(server_message(&"x\n".repeat(50)).lines().count(), 20);
        assert_eq!(server_message(&"y".repeat(5000)).len(), 1000);
        assert_eq!(server_prompt(&"z".repeat(500)).len(), 200);
    }
}

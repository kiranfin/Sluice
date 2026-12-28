//! Writing a name as one word of a shell command.

/// `word` the way sh, bash, zsh, csh and fish all read it as it is. `None` if it has control
/// characters, which a terminal would act on before any shell reads them.
#[must_use]
pub fn shell_quote(word: &str) -> Option<String> {
    if word.chars().any(char::is_control) {
        return None;
    }
    let mut quoted = String::from("'");
    for letter in word.chars() {
        // These stand outside the quotes: fish reads a backslash inside single quotes as an
        // escape, and csh expands `!` there.
        if matches!(letter, '\'' | '\\' | '!') {
            quoted.extend(['\'', '\\', letter, '\'']);
        } else {
            quoted.push(letter);
        }
    }
    quoted.push('\'');
    Some(quoted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_names_stay_one_word() {
        let cases = [
            ("/srv/site", "'/srv/site'"),
            ("a b", "'a b'"),
            ("a'b", r"'a'\''b'"),
            (r"'; rm -rf ~; '", r"''\''; rm -rf ~; '\'''"),
            (r"\'", r"''\\''\'''"),
            ("$(reboot) `id` $HOME", "'$(reboot) `id` $HOME'"),
            ("hello!", r"'hello'\!''"),
        ];
        for (word, quoted) in cases {
            assert_eq!(shell_quote(word).as_deref(), Some(quoted), "{word}");
        }
    }

    #[test]
    fn control_characters_are_refused() {
        for word in ["a\nb", "a\rb", "a\tb", "a\u{1b}[31m", "a\u{7f}", "a\u{9b}"] {
            assert_eq!(shell_quote(word), None, "{word:?}");
        }
    }
}

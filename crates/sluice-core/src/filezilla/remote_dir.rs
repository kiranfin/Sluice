//! `FileZilla` writes server folders as `type prefix-length [prefix] (length name)*`,
//! for example `1 0 3 var 3 www`.

/// The folder as a normal path, or `None` if there is none or it is not understood.
pub(super) fn decode(stored: &str) -> Option<String> {
    let mut rest = stored.trim_end();
    let _server_type = word(&mut rest)?;
    let prefix_length: usize = word(&mut rest)?.parse().ok()?;
    if prefix_length > 0 {
        take(&mut rest, prefix_length)?;
    }
    let mut path = String::new();
    while !rest.is_empty() {
        let length: usize = word(&mut rest)?.parse().ok()?;
        path.push('/');
        path.push_str(take(&mut rest, length)?);
    }
    (!path.is_empty()).then_some(path)
}

/// The text up to the next space.
fn word<'a>(rest: &mut &'a str) -> Option<&'a str> {
    if rest.is_empty() {
        return None;
    }
    let (word, tail) = rest.split_once(' ').unwrap_or((rest, ""));
    *rest = tail;
    Some(word)
}

/// The next `length` characters, which may contain spaces, and the space after them.
fn take<'a>(rest: &mut &'a str, length: usize) -> Option<&'a str> {
    let end = rest
        .char_indices()
        .map(|(index, _)| index)
        .chain([rest.len()])
        .nth(length)?;
    let (taken, tail) = rest.split_at(end);
    *rest = tail.strip_prefix(' ').unwrap_or(tail);
    Some(taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_names_with_spaces_and_umlauts() {
        assert_eq!(decode("1 0 3 var 3 www").as_deref(), Some("/var/www"));
        assert_eq!(
            decode("1 0 9 my folder 2 üb").as_deref(),
            Some("/my folder/üb")
        );
    }

    #[test]
    fn nothing_or_nonsense_means_no_folder() {
        assert_eq!(decode(""), None);
        assert_eq!(decode("1 0"), None);
        assert_eq!(decode("1 0 99 var"), None);
    }
}

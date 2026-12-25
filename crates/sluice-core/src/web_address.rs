//! The address under which a browser reaches what lies on a server.

/// Whether `text` can be the web address of a folder: `http` or `https`, with a host and
/// without what would swallow the path that is put behind it.
#[must_use]
pub fn is_web_address(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    let breaks = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '?' | '#');
    rest.is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/')) && !text.contains(breaks)
}

/// The address of what lies `names` below the folder with the address `base`.
pub(crate) fn web_url(base: &str, names: &[&str]) -> Option<String> {
    if !is_web_address(base) {
        return None;
    }
    if names.is_empty() {
        return Some(base.to_owned());
    }
    let mut url = base.trim_end_matches('/').to_owned();
    for name in names {
        url.push('/');
        encode(name, &mut url);
    }
    Some(url)
}

/// Percent encoding of everything that is not plain in a path.
fn encode(name: &str, into: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            into.push(char::from(byte));
        } else {
            into.push('%');
            into.push(char::from(HEX[usize::from(byte >> 4)]));
            into.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_addresses_are_taken() {
        for good in ["https://example.net", "HTTP://a.test:8080/site/"] {
            assert!(is_web_address(good), "{good}");
        }
        let bad = [
            "example.net",
            "https://",
            "https:///x",
            "ftp://a.test",
            "javascript:alert(1)",
            "file:///c:/",
            "https://a.test/?page=",
            "https://a.test/#top",
            "https://a test",
            "https://a.test\n",
        ];
        for text in bad {
            assert!(!is_web_address(text), "{text:?}");
        }
    }

    #[test]
    fn names_are_encoded_behind_the_address() {
        let url = web_url("https://a.test/", &["über uns", "100% #1?.html"]);
        assert_eq!(
            url.as_deref(),
            Some("https://a.test/%C3%BCber%20uns/100%25%20%231%3F.html")
        );
        assert_eq!(
            web_url("https://a.test/", &[]).as_deref(),
            Some("https://a.test/")
        );
        assert_eq!(web_url("a.test", &["x"]), None);
    }
}

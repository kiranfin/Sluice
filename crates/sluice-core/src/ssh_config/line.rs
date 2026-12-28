//! One line of the configuration: a keyword and its values.

/// A line that says something.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Line {
    /// In lower case, since `ssh` does not tell `Host` from `host`.
    pub(super) keyword: String,
    /// The values, without their quotes.
    pub(super) values: Vec<String>,
}

/// `None` for an empty line or a comment.
pub(super) fn parse(line: &str) -> Option<Line> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let end = line.find(|c: char| c.is_whitespace() || c == '=');
    let (keyword, rest) = line.split_at(end.unwrap_or(line.len()));
    if keyword.is_empty() {
        return None;
    }
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    Some(Line {
        keyword: keyword.to_ascii_lowercase(),
        values: values(rest),
    })
}

/// Splits at spaces outside quotes. A `#` that starts a value ends the line. A backslash only
/// escapes a quote, a space or another backslash, so that Windows paths stay as written.
fn values(text: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut value: Option<String> = None;
    let mut quote = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let escaped = chars.next_if(|next| matches!(next, '"' | '\'' | '\\' | ' '));
                value.get_or_insert_default().push(escaped.unwrap_or('\\'));
            }
            c if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => {
                quote = Some(c);
                value.get_or_insert_default();
            }
            c if quote.is_none() && c.is_whitespace() => values.extend(value.take()),
            '#' if quote.is_none() && value.is_none() => break,
            c => value.get_or_insert_default().push(c),
        }
    }
    values.extend(value);
    values
}

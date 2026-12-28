//! What a screen reader says for a line that shows several things: the parts that are
//! there, one after the other, so that nothing is only seen.

use gpui_kit::SharedString;

/// Joins `parts` into one sentence and leaves out the empty ones.
pub fn spoken<'a>(parts: impl IntoIterator<Item = &'a str>) -> SharedString {
    let said: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    said.join(", ").into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_empty_is_left_out() {
        let said = spoken(["index.html", "", "8,4 KB", "", "Neu"]);
        assert_eq!(said, "index.html, 8,4 KB, Neu");
    }
}

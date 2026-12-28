//! Names that are left out when folders are compared and uploaded.

use serde::{Deserialize, Serialize};

/// Kept off a server unless the user says otherwise, so that one click publishes no secrets
/// and no clutter.
const STANDARD: [&str; 3] = [".git", "node_modules", ".env*"];

/// The ignored names of one server. `*` stands for any text, case does not matter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IgnoreRules(Vec<String>);

impl Default for IgnoreRules {
    fn default() -> Self {
        Self(STANDARD.map(str::to_owned).into())
    }
}

impl IgnoreRules {
    /// Reads a comma separated list. An empty text ignores nothing.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let patterns = text.split(',').map(str::trim);
        Self(
            patterns
                .filter(|pattern| !pattern.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The list as the user edits it.
    #[must_use]
    pub fn to_text(&self) -> String {
        self.0.join(", ")
    }

    /// The names as patterns for `find`, in which only `*` keeps its meaning.
    #[must_use]
    pub fn find_patterns(&self) -> Vec<String> {
        self.0.iter().map(|name| as_find_pattern(name)).collect()
    }

    /// Whether an entry called `name` is left out.
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.0
            .iter()
            .any(|pattern| wildcard(&pattern.to_lowercase(), &name))
    }
}

/// `pattern` with everything `find` reads in its own way taken literally, except `*`.
pub(crate) fn as_find_pattern(pattern: &str) -> String {
    let mut escaped = String::with_capacity(pattern.len());
    for letter in pattern.chars() {
        if matches!(letter, '?' | '[' | ']' | '\\') {
            escaped.push('\\');
        }
        escaped.push(letter);
    }
    escaped
}

/// Whether `name` fits `pattern`, in which `*` stands for any text.
pub(crate) fn wildcard(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = parts.collect();
    let Some(last) = parts.pop() else {
        return rest.is_empty();
    };
    for part in parts {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_list_keeps_secrets_and_clutter_back() {
        let rules = IgnoreRules::default();
        for name in [
            ".git",
            "node_modules",
            ".env",
            ".env.production",
            ".ENV.local",
        ] {
            assert!(rules.matches(name), "{name}");
        }
        for name in [".gitignore", "env", "index.html", "my.env"] {
            assert!(!rules.matches(name), "{name}");
        }
    }

    #[test]
    fn a_star_stands_for_any_text_anywhere() {
        let rules = IgnoreRules::parse("*.log, build*final, a*b*c");
        assert!(rules.matches("x.log"));
        assert!(rules.matches("build-1-final"));
        assert!(rules.matches("a-b-b-c"));
        assert!(!rules.matches("a-c"));
        assert!(!rules.matches("log"));
    }

    #[test]
    fn the_text_form_round_trips_and_may_be_empty() {
        let rules = IgnoreRules::parse(" .git ,, dist ");
        assert_eq!(rules.to_text(), ".git, dist");
        assert!(!IgnoreRules::parse("").matches(".git"));
    }
}

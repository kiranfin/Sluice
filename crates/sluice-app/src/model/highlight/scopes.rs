//! Which color the scopes of the parser stand for.

use std::sync::LazyLock;

use syntect::parsing::{Scope, ScopeStack};

/// The colors code is shown in. The theme has to have one for each of these names.
#[cfg(test)]
pub(crate) const COLOR_NAMES: [&str; 8] = [
    "comment", "string", "keyword", "number", "function", "tag", "property", "variable",
];

/// Scope prefixes and their color, the narrower ones first. `None` leaves the decision to
/// the enclosing scope, against a broader rule further down.
const RULES: [(&str, Option<&str>); 47] = [
    ("comment", Some("comment")),
    // Quotes and comment signs look like what they enclose.
    ("punctuation.definition.string", None),
    ("punctuation.definition.comment", None),
    ("punctuation.definition.tag", Some("tag")),
    // The nginx syntax wraps all arguments of a directive in this one.
    ("punctuation.definition.variable.nginx", None),
    ("punctuation.definition.variable", Some("variable")),
    ("constant.character.escape", None),
    // Ports and addresses in nginx.
    ("string.ipaddress", Some("number")),
    ("string", Some("string")),
    ("constant.numeric", Some("number")),
    ("constant.language", Some("keyword")),
    ("constant.other.color", Some("number")),
    ("keyword.operator", None),
    ("keyword.other.unit", Some("number")),
    ("keyword.name.ini", Some("property")),
    ("keyword", Some("keyword")),
    ("storage", Some("keyword")),
    // Keys, which some syntaxes call tags.
    ("entity.name.tag.yaml", Some("property")),
    ("entity.name.tag.toml", Some("property")),
    ("entity.name.tag", Some("tag")),
    ("entity.name.section", Some("tag")),
    ("markup.heading", Some("tag")),
    // CSS selectors.
    ("entity.other.attribute-name.class.css", Some("tag")),
    ("entity.other.attribute-name.id.css", Some("tag")),
    ("entity.other.attribute-name", Some("property")),
    ("support.type.property-name", Some("property")),
    ("support.type.custom-property", Some("property")),
    ("entity.other.custom-property", Some("property")),
    ("meta.property-name", Some("property")),
    ("variable.other.member", Some("property")),
    ("variable.other.property", Some("property")),
    ("variable.function", Some("function")),
    ("variable.parameter", None),
    // In script languages every name is one of these; colored, it would all look alike.
    ("variable.other.readwrite.js", None),
    ("variable.other.readwrite.ts", None),
    ("variable.other.readwrite.tsx", None),
    ("variable", Some("variable")),
    ("entity.name", Some("function")),
    ("support.function", Some("function")),
    ("support.class", Some("function")),
    ("support.type", Some("function")),
    ("markup.raw", Some("string")),
    ("markup.inserted", Some("string")),
    ("markup.deleted", Some("number")),
    ("markup.bold", Some("keyword")),
    ("markup.italic", Some("keyword")),
    ("markup.underline.link", Some("function")),
];

/// What names a key, in formats where the key itself looks like a string.
const KEYS: &str = "meta.mapping.key";

static PARSED: LazyLock<Vec<(Scope, Option<&str>)>> = LazyLock::new(|| {
    let rule = |(prefix, color)| Some((Scope::new(prefix).ok()?, color));
    RULES.into_iter().filter_map(rule).collect()
});

static KEY: LazyLock<Option<Scope>> = LazyLock::new(|| Scope::new(KEYS).ok());

/// The color of text inside these scopes, `None` for plain text. The innermost scope that
/// names something wins.
pub(super) fn color_of(stack: &ScopeStack) -> Option<&'static str> {
    let named = |scope: &Scope| {
        let rule = PARSED
            .iter()
            .find(|(prefix, _)| prefix.is_prefix_of(*scope));
        rule.and_then(|(_, color)| *color)
    };
    let color = stack.scopes.iter().rev().find_map(named)?;
    let is_key = |scope: &Scope| KEY.is_some_and(|key| key.is_prefix_of(*scope));
    if color == "string" && stack.scopes.iter().any(is_key) {
        return Some("property");
    }
    Some(color)
}

#[cfg(test)]
mod tests {
    use syntect::parsing::ParseScopeError;

    use super::*;

    fn color(scopes: &str) -> Result<Option<&'static str>, ParseScopeError> {
        Ok(color_of(&scopes.parse()?))
    }

    #[test]
    fn the_innermost_scope_that_names_something_decides() {
        let cases = [
            (
                "source.shell string.quoted punctuation.definition.string",
                Some("string"),
            ),
            (
                "source.shell string.quoted variable.other",
                Some("variable"),
            ),
            (
                "meta.mapping.key.json string.quoted.double.json",
                Some("property"),
            ),
            (
                "meta.mapping.value.json string.quoted.double.json",
                Some("string"),
            ),
            ("source.nginx punctuation.definition.variable.nginx", None),
            (
                "string.unquoted.plain.out.yaml entity.name.tag.yaml",
                Some("property"),
            ),
            (
                "meta.tag.html entity.other.attribute-name.class.html",
                Some("property"),
            ),
            (
                "meta.selector.css entity.other.attribute-name.class.css",
                Some("tag"),
            ),
            ("source.js meta.group.js", None),
        ];
        for (scopes, expected) in cases {
            assert_eq!(color(scopes).unwrap(), expected, "{scopes}");
        }
    }

    #[test]
    fn every_rule_is_a_scope_and_names_a_color_of_the_theme() {
        assert_eq!(PARSED.len(), RULES.len());
        assert!(KEY.is_some());
        for color in RULES.iter().filter_map(|(_, color)| *color) {
            assert!(COLOR_NAMES.contains(&color), "{color}");
        }
    }
}

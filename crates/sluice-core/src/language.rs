//! What kind of code a file holds, as far as its name and first line tell.

/// A type of file, as the built-in editor names and colors it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    /// What the type is called.
    pub name: &'static str,
    /// The name of the syntax that colors it. Plain text has none.
    pub syntax: Option<&'static str>,
}

/// How the files of one type are called. Names and endings are in lower case.
struct Rule {
    language: Language,
    names: &'static [&'static str],
    endings: &'static [&'static str],
}

const fn rule(
    name: &'static str,
    syntax: &'static str,
    names: &'static [&'static str],
    endings: &'static [&'static str],
) -> Rule {
    let language = Language {
        name,
        syntax: Some(syntax),
    };
    Rule {
        language,
        names,
        endings,
    }
}

const BASH_FILES: &[&str] = &[
    ".bash_aliases",
    ".bash_logout",
    ".bash_profile",
    ".bashrc",
    ".profile",
    ".zshrc",
];
const APACHE_FILES: &[&str] = &[
    ".htaccess",
    ".htgroups",
    ".htpasswd",
    "apache2.conf",
    "httpd.conf",
];

/// Where the colors know a type by another name, or not at all, it is mapped here: JSX is
/// colored as TSX and a systemd unit as INI. `PowerShell` has no syntax and stays plain.
/// Files ending in `.conf` come in too many forms to take them all for nginx.
#[rustfmt::skip]
const RULES: &[Rule] = &[
    rule("HTML", "HTML", &[], &["htm", "html", "shtml", "xhtml"]),
    rule("CSS", "CSS", &[], &["css"]),
    rule("SCSS", "SCSS", &[], &["scss"]),
    rule("JavaScript", "JavaScript", &[], &["cjs", "js", "mjs"]),
    rule("TypeScript", "TypeScript", &[], &["cts", "mts", "ts"]),
    rule("JSX", "TypeScriptReact", &[], &["jsx"]),
    rule("TSX", "TypeScriptReact", &[], &["tsx"]),
    rule("PHP", "PHP", &[], &["php", "phtml"]),
    rule("Vue", "Vue Component", &[], &["vue"]),
    rule("Svelte", "Svelte", &[], &["svelte"]),
    rule("Twig", "HTML (Twig)", &[], &["twig"]),
    rule("JSON", "JSON", &["composer.lock"], &["json"]),
    rule("YAML", "YAML", &[], &["yaml", "yml"]),
    rule("TOML", "TOML", &["cargo.lock"], &["toml"]),
    rule("INI", "INI", &[".editorconfig"], &["cfg", "cnf", "conf", "ini", "service", "socket", "timer"]),
    rule(".env", "DotENV", &[".env"], &["env"]),
    rule("XML", "XML", &[], &["xml", "xsd", "xsl", "xslt"]),
    rule("SVG", "XML", &[], &["svg"]),
    rule("nginx", "nginx", &["nginx.conf"], &[]),
    rule("Apache", "Apache Conf", APACHE_FILES, &["htaccess"]),
    rule("Dockerfile", "Dockerfile", &["containerfile", "dockerfile"], &["dockerfile"]),
    rule("Makefile", "Makefile", &["gnumakefile", "makefile"], &["mak", "mk"]),
    rule("Crontab", "Crontab", &["crontab"], &["crontab"]),
    rule("SSH Config", "SSH Config", &["ssh_config"], &[]),
    rule("SSHD Config", "SSHD Config", &["sshd_config"], &[]),
    rule("Bash", "Bourne Again Shell (bash)", BASH_FILES, &["bash", "sh", "zsh"]),
    rule("Batch", "Batch File", &[], &["bat", "cmd"]),
    rule("Python", "Python", &[], &["py", "pyw"]),
    rule("Ruby", "Ruby", &["gemfile", "rakefile", "vagrantfile"], &["rb"]),
    rule("Go", "Go", &[], &["go"]),
    rule("Rust", "Rust", &[], &["rs"]),
    rule("Java", "Java", &[], &["java"]),
    rule("Kotlin", "Kotlin", &[], &["kt", "kts"]),
    rule("C", "C", &[], &["c", "h"]),
    rule("C++", "C++", &[], &["cc", "cpp", "cxx", "hh", "hpp", "hxx"]),
    rule("C#", "C#", &[], &["cs"]),
    rule("Lua", "Lua", &[], &["lua"]),
    rule("SQL", "SQL", &[], &["sql"]),
    rule("Markdown", "Markdown", &[], &["markdown", "md"]),
    rule("CSV", "Comma Separated Values", &[], &["csv", "tsv"]),
    rule("Log", "log", &[], &["log"]),
    rule("Diff", "Diff", &[], &["diff", "patch"]),
];

/// Files that carry something behind their name, such as `.env.local`.
const PREFIXES: [(&str, &str); 2] = [(".env.", ".env"), ("dockerfile.", "Dockerfile")];

impl Language {
    /// Text of no known type: no colors, but it can still be edited.
    pub const PLAIN: Self = Self {
        name: "Text",
        syntax: None,
    };

    /// The type of the file `name`: told by the whole name, else by its ending, else by its
    /// `first_line`.
    #[must_use]
    pub fn of(name: &str, first_line: &str) -> Self {
        let name = name.to_ascii_lowercase();
        by_name(&name)
            .or_else(|| by_ending(&name))
            .or_else(|| by_prefix(&name))
            .or_else(|| by_first_line(first_line))
            .unwrap_or(Self::PLAIN)
    }

    /// All types with colors.
    pub fn colored() -> impl Iterator<Item = Self> {
        RULES.iter().map(|rule| rule.language)
    }
}

fn by_name(name: &str) -> Option<Language> {
    let found = RULES.iter().find(|rule| rule.names.contains(&name));
    found.map(|rule| rule.language)
}

fn by_ending(name: &str) -> Option<Language> {
    let (_, ending) = name.rsplit_once('.')?;
    let found = RULES.iter().find(|rule| rule.endings.contains(&ending));
    found.map(|rule| rule.language)
}

fn by_prefix(name: &str) -> Option<Language> {
    let (_, language) = PREFIXES
        .iter()
        .find(|(prefix, _)| name.starts_with(prefix))?;
    named(language)
}

fn named(language: &str) -> Option<Language> {
    Language::colored().find(|known| known.name == language)
}

fn by_first_line(line: &str) -> Option<Language> {
    if line.starts_with("<?php") {
        return named("PHP");
    }
    if line.starts_with("<?xml") {
        return named("XML");
    }
    let mut words = line.strip_prefix("#!")?.split_whitespace();
    let mut program = words.next()?.rsplit('/').next()?;
    // `#!/usr/bin/env python3` names the interpreter behind `env` and its own options.
    if program == "env" {
        program = words.find(|word| !word.starts_with('-') && !word.contains('='))?;
    }
    let version = |sign: char| sign.is_ascii_digit() || sign == '.';
    named(match program.trim_end_matches(version) {
        "ash" | "bash" | "dash" | "ksh" | "sh" | "zsh" => "Bash",
        "lua" => "Lua",
        "node" | "nodejs" => "JavaScript",
        "php" => "PHP",
        "python" => "Python",
        "ruby" => "Ruby",
        _ => return None,
    })
}

#[cfg(test)]
mod tests;

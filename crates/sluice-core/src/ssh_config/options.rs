//! What the configuration says about one name: the blocks that fit it, the first value of each
//! setting.

use super::{line::Line, load::Entry, path::fits};

/// The settings of one name that a profile is made of.
#[derive(Debug, Default)]
pub(super) struct Options {
    pub(super) host_name: Option<String>,
    pub(super) user: Option<String>,
    pub(super) port: Option<String>,
    /// All of them, in order. `ssh` collects these.
    pub(super) identity_files: Vec<String>,
    pub(super) proxy: Option<Proxy>,
    /// A `Match` block that may apply would change one of the above.
    pub(super) depends_on_match: bool,
}

/// How to get there. Whichever of `ProxyJump` and `ProxyCommand` comes first counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Proxy {
    Direct,
    Jump(String),
    Command,
}

/// Whether the settings of a block count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Applies {
    No,
    /// Behind a condition that cannot be decided here.
    Maybe,
    Yes,
}

pub(super) fn options(entries: &[Entry], name: &str) -> Options {
    let mut options = Options::default();
    walk(entries, name, Applies::Yes, &mut options);
    options
}

/// `around` is how the block applies that holds these entries.
fn walk(entries: &[Entry], name: &str, around: Applies, options: &mut Options) {
    let mut applies = around;
    for entry in entries {
        match entry {
            Entry::Host(patterns) => applies = around.min(host(patterns, name)),
            Entry::Match(conditions) => {
                let host_name = options.host_name.as_deref().unwrap_or(name);
                applies = around.min(matching(conditions, name, host_name));
            }
            Entry::Include(included) => walk(included, name, applies, options),
            Entry::Setting(line) => match applies {
                Applies::Yes => options.take(line),
                Applies::Maybe => options.depends_on_match |= options.would_take(line),
                Applies::No => {}
            },
        }
    }
}

fn host(patterns: &[String], name: &str) -> Applies {
    let patterns = patterns.iter().map(String::as_str);
    if listed(patterns, name) {
        Applies::Yes
    } else {
        Applies::No
    }
}

/// Some pattern fits and no negated one does.
fn listed<'a>(patterns: impl Iterator<Item = &'a str>, name: &str) -> bool {
    let mut found = false;
    for pattern in patterns {
        match pattern.strip_prefix('!') {
            Some(not) if fits(not, name) => return false,
            Some(_) => {}
            None => found |= fits(pattern, name),
        }
    }
    found
}

/// `Match all` applies, a host condition that fails rules the block out, and everything else
/// stays open.
fn matching(conditions: &[String], name: &str, host_name: &str) -> Applies {
    let mut conditions = conditions.iter();
    let mut applies = Applies::Yes;
    while let Some(condition) = conditions.next() {
        let negated = condition.starts_with('!');
        let keyword = condition.trim_start_matches('!').to_ascii_lowercase();
        let against = match keyword.as_str() {
            "all" if !negated => continue,
            "all" => return Applies::No,
            "host" => host_name,
            "originalhost" => name,
            "canonical" | "final" => {
                applies = Applies::Maybe;
                continue;
            }
            _ => {
                // The argument of a condition that cannot be decided.
                conditions.next();
                applies = Applies::Maybe;
                continue;
            }
        };
        let patterns = conditions.next().map_or("", String::as_str);
        if listed(patterns.split(','), against) == negated {
            return Applies::No;
        }
        applies = Applies::Maybe;
    }
    applies
}

impl Options {
    fn would_take(&self, line: &Line) -> bool {
        match line.keyword.as_str() {
            "hostname" => self.host_name.is_none(),
            "user" => self.user.is_none(),
            "port" => self.port.is_none(),
            "identityfile" => self.identity_files.is_empty(),
            "proxyjump" | "proxycommand" => self.proxy.is_none(),
            _ => false,
        }
    }

    fn take(&mut self, line: &Line) {
        let Some(value) = line.values.first() else {
            return;
        };
        let wanted = self.would_take(line);
        let none = value.eq_ignore_ascii_case("none");
        match line.keyword.as_str() {
            "identityfile" => self.identity_files.push(value.clone()),
            _ if !wanted => {}
            "hostname" => self.host_name = Some(value.clone()),
            "user" => self.user = Some(value.clone()),
            "port" => self.port = Some(value.clone()),
            "proxyjump" | "proxycommand" if none => self.proxy = Some(Proxy::Direct),
            "proxyjump" => self.proxy = Some(Proxy::Jump(value.clone())),
            "proxycommand" => self.proxy = Some(Proxy::Command),
            _ => {}
        }
    }
}

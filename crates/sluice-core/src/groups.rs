//! Saved servers in their groups, as every list of them shows them.

use std::collections::{BTreeMap, BTreeSet};

use crate::ServerProfile;

/// The servers of one group, in the order they were added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerGroup<'a> {
    /// `None` for the servers without a group.
    pub name: Option<&'a str>,
    /// Each with its place in the saved list.
    pub servers: Vec<(usize, &'a ServerProfile)>,
}

impl<'a> ServerGroup<'a> {
    /// What a list shows below the heading: everything, or of a folded group only what has
    /// to stay in sight.
    #[must_use]
    pub fn shown(
        &self,
        folded: &BTreeSet<String>,
        stays: impl Fn(&ServerProfile) -> bool,
    ) -> Vec<(usize, &'a ServerProfile)> {
        let folded = self.name.is_some_and(|name| folded.contains(name));
        let mut servers = self.servers.clone();
        servers.retain(|(_, server)| !folded || stays(server));
        servers
    }
}

/// The servers without a group first, then the groups by name.
#[must_use]
pub fn grouped(servers: &[ServerProfile]) -> Vec<ServerGroup<'_>> {
    let mut groups = BTreeMap::new();
    for (index, server) in servers.iter().enumerate() {
        let name = server.group.as_deref().filter(|name| !name.is_empty());
        let key = name.map(|name| (alphabetical(name), name));
        let group = groups.entry(key).or_insert_with(|| ServerGroup {
            name,
            servers: Vec::new(),
        });
        group.servers.push((index, server));
    }
    groups.into_values().collect()
}

/// What a name is sorted by, so that umlauts stand with their vowel.
fn alphabetical(name: &str) -> String {
    name.to_lowercase()
        .replace('ä', "a")
        .replace('ö', "o")
        .replace('ü', "u")
        .replace('ß', "ss")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::profile;

    fn server(name: &str, group: Option<&str>) -> ServerProfile {
        let mut server = profile("example.net");
        server.name = name.into();
        server.group = group.map(str::to_owned);
        server
    }

    fn names<'a>(servers: &[(usize, &'a ServerProfile)]) -> Vec<&'a str> {
        servers
            .iter()
            .map(|(_, server)| server.name.as_str())
            .collect()
    }

    #[test]
    fn servers_without_a_group_come_first_and_groups_follow_the_alphabet() {
        let servers = [
            server("a", Some("Zahnarzt")),
            server("b", Some("Übung")),
            server("c", None),
            server("d", Some("verein")),
            server("e", Some("Zahnarzt")),
            server("f", Some("")),
        ];

        let groups = grouped(&servers);

        let headings: Vec<_> = groups.iter().map(|group| group.name).collect();
        assert_eq!(
            headings,
            [None, Some("Übung"), Some("verein"), Some("Zahnarzt")]
        );
        assert_eq!(names(&groups[0].servers), ["c", "f"]);
        assert_eq!(names(&groups[3].servers), ["a", "e"]);
        assert_eq!(groups[3].servers[1].0, 4, "the place in the saved list");
    }

    #[test]
    fn a_folded_group_only_shows_what_has_to_stay_in_sight() {
        let servers = [
            server("a", None),
            server("b", Some("web")),
            server("c", Some("web")),
        ];
        let folded = BTreeSet::from(["web".to_owned()]);
        let groups = grouped(&servers);
        let connected = |server: &ServerProfile| server.name == "c";

        assert_eq!(names(&groups[0].shown(&folded, |_| false)), ["a"]);
        assert_eq!(names(&groups[1].shown(&folded, connected)), ["c"]);
        assert_eq!(
            names(&groups[1].shown(&BTreeSet::new(), connected)),
            ["b", "c"]
        );
    }
}

use super::*;
use crate::profile::tests::profile;

/// Servers called like their hosts, each reached through the one named beside it.
fn saved(servers: &[(&str, Option<&str>)]) -> Vec<ServerProfile> {
    let build = |(name, jump): &(&str, Option<&str>)| {
        let mut server = profile(name);
        server.id = ServerId((*name).into());
        server.jump = jump.map(|hop| ServerId(hop.into()));
        server
    };
    servers.iter().map(build).collect()
}

fn hosts(servers: &[&ServerProfile]) -> Vec<String> {
    servers.iter().map(|server| server.host.clone()).collect()
}

fn id(name: &str) -> ServerId {
    ServerId(name.into())
}

#[test]
fn the_way_starts_at_the_first_jump_host() {
    let list = saved(&[
        ("db", Some("inner")),
        ("inner", Some("door")),
        ("door", None),
    ]);

    assert_eq!(
        hosts(&route(&list, &list[0]).unwrap()),
        ["door", "inner", "db"]
    );
    assert_eq!(hosts(&route(&list, &list[2]).unwrap()), ["door"]);
}

#[test]
fn a_missing_jump_host_is_never_a_direct_connection() {
    let list = saved(&[("db", Some("gone"))]);
    assert_eq!(route(&list, &list[0]), Err(RouteError::Missing));
}

#[test]
fn a_circle_is_refused() {
    let list = saved(&[("a", Some("b")), ("b", Some("a")), ("c", Some("c"))]);
    for server in &list {
        assert_eq!(route(&list, server), Err(RouteError::Circle));
    }
}

#[test]
fn only_sftp_goes_through_a_jump_host() {
    let mut list = saved(&[("db", Some("door")), ("door", None)]);
    list[1].protocol = Protocol::Ftp;
    assert_eq!(route(&list, &list[0]), Err(RouteError::NotSftp));
    assert!(route(&list, &list[1]).is_ok(), "on its own it is fine");
    list[1].protocol = Protocol::Sftp;
    list[0].protocol = Protocol::Ftps;
    assert_eq!(route(&list, &list[0]), Err(RouteError::NotSftp));
}

#[test]
fn only_servers_that_make_no_circle_are_offered() {
    let mut list = saved(&[
        ("door", None),
        ("inner", Some("door")),
        ("db", Some("inner")),
        ("web", None),
        ("lost", Some("gone")),
    ]);
    list[3].protocol = Protocol::Ftps;
    let offered = |this: Option<&ServerId>| {
        let fits = |hop: &&ServerProfile| may_jump_through(&list, this, hop);
        hosts(&list.iter().filter(fits).collect::<Vec<_>>())
    };

    assert_eq!(offered(Some(&id("door"))), Vec::<String>::new());
    assert_eq!(offered(Some(&id("inner"))), ["door"]);
    assert_eq!(offered(None), ["door", "inner", "db"]);
}

#[test]
fn everyone_behind_a_server_is_named() {
    let list = saved(&[
        ("door", None),
        ("inner", Some("door")),
        ("db", Some("inner")),
        ("web", None),
        ("a", Some("b")),
        ("b", Some("a")),
    ]);

    assert_eq!(hosts(&reached_through(&list, &id("door"))), ["inner", "db"]);
    assert_eq!(hosts(&reached_through(&list, &id("inner"))), ["db"]);
    assert_eq!(
        hosts(&reached_through(&list, &id("web"))),
        Vec::<String>::new()
    );
}

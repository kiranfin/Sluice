use std::path::PathBuf;

use super::*;
use crate::profile::tests::profile;

fn command(path: &str, folder: bool) -> Option<String> {
    let server = profile("example.net");
    scp_command(&[&server], &RemotePath::parse(path), folder)
}

/// The one argument that names the file, as the command writes it.
fn source(path: &str) -> String {
    let command = command(path, false).unwrap();
    let after = command.strip_prefix("scp -s -- ").unwrap();
    after.strip_suffix(" .").unwrap().to_owned()
}

#[test]
fn paths_stand_one_below_the_other() {
    let paths = ["/srv/a b".to_owned(), "/srv/c".to_owned()];
    assert_eq!(path_lines(&paths).unwrap(), "/srv/a b\n/srv/c");
}

#[test]
fn a_name_that_would_add_a_line_is_not_copied() {
    for name in [
        "/srv/a\nrm -rf ~",
        "/srv/a\rb",
        "/srv/a\u{1b}[2J",
        "/srv/a\tb",
    ] {
        assert_eq!(path_lines(&[name.to_owned()]), None, "{name:?}");
    }
}

#[test]
fn the_command_names_port_key_and_folder_only_where_needed() {
    assert_eq!(
        command("/srv/index.html", false).unwrap(),
        "scp -s -- 'deploy@example.net:/srv/index.html' ."
    );
    let mut server = profile("example.net");
    server.port = 2222;
    server.login = Login::KeyFile {
        path: PathBuf::from(r"C:\Users\Ann O'Neil\key"),
    };
    assert_eq!(
        scp_command(&[&server], &RemotePath::parse("/srv/site"), true).unwrap(),
        r"scp -s -P 2222 -i 'C:\Users\Ann O''Neil\key' -r -- 'deploy@example.net:/srv/site' ."
    );
}

#[test]
fn an_address_of_the_sixth_version_stands_in_brackets() {
    let path = RemotePath::parse("/a");
    for host in ["2001:db8::1", "[2001:db8::1]"] {
        let command = scp_command(&[&profile(host)], &path, false).unwrap();
        assert!(command.contains("'deploy@[2001:db8::1]:/a'"), "{command}");
    }
}

#[test]
fn a_hostile_name_stays_inside_its_quotes() {
    let base = "'deploy@example.net:/srv/";
    assert_eq!(
        source("/srv/'; rm -rf ~; '"),
        format!("{base}''; rm -rf ~; '''")
    );
    assert_eq!(
        source("/srv/$(id) `n` %x%"),
        format!("{base}$(id) `n` %x%'")
    );
    // The curly quotes end a quoted text in PowerShell, too.
    for quote in ['\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'] {
        let name = format!("/srv/a{quote};id");
        assert_eq!(source(&name), format!("{base}a{quote}{quote};id'"));
    }
}

#[test]
fn signs_scp_reads_as_a_pattern_are_taken_literally() {
    let source = source("/srv/a[1]*?.txt");
    assert_eq!(source, "'deploy@example.net:/srv/a[[]1][*][?].txt'");
}

#[test]
fn what_cannot_be_written_safely_gets_no_command() {
    for name in ["/srv/a\nb", "/srv/a\"b", "/srv/a\\b", "/srv/a\u{0}b"] {
        assert_eq!(command(name, false), None, "{name:?}");
    }
}

#[test]
fn only_sftp_servers_have_a_command() {
    let mut server = profile("example.net");
    server.protocol = Protocol::Ftps;
    assert_eq!(
        scp_command(&[&server], &RemotePath::parse("/a"), false),
        None
    );
}

#[test]
fn jump_hosts_are_named_in_the_order_they_are_passed() {
    let mut door = profile("door.example.net");
    door.user = "kiran".into();
    door.port = 2222;
    let mut inner = profile("2001:db8::2");
    inner.user.clear();
    let db = profile("localhost");

    let command = scp_command(&[&door, &inner, &db], &RemotePath::parse("/a"), false);

    assert_eq!(
        command.unwrap(),
        "scp -s -J 'kiran@door.example.net:2222,[2001:db8::2]' -- 'deploy@localhost:/a' ."
    );
}

#[test]
fn a_jump_host_a_shell_would_read_into_gets_no_command() {
    let path = RemotePath::parse("/a");
    let hostile = [
        "a;id",
        "a b",
        "$(id)",
        "a`n`",
        "-oProxyCommand=x",
        "a%h",
        "a|b",
        "a'b",
    ];
    for name in hostile {
        let good = profile("example.net");
        let mut user = profile("door.test");
        user.user = name.into();
        for bad in [profile(name), user] {
            assert_eq!(scp_command(&[&bad, &good], &path, false), None, "{name:?}");
            assert_eq!(scp_command(&[&good, &bad], &path, false), None, "{name:?}");
        }
    }
}

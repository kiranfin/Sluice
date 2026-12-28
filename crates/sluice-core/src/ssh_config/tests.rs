use std::collections::BTreeMap;

use super::*;
use crate::{Login, ServerProfile};

/// Files in memory, all below the home folder.
#[derive(Default)]
struct Fake(BTreeMap<PathBuf, String>);

impl SshFiles for Fake {
    fn read(&self, file: &Path) -> io::Result<String> {
        let text = self.0.get(file).cloned();
        text.ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<String>> {
        let inside = self.0.keys().filter(|file| file.parent() == Some(folder));
        let names = inside.filter_map(|file| file.file_name()?.to_str());
        Ok(names.map(str::to_owned).collect())
    }

    fn is_file(&self, file: &Path) -> bool {
        self.0.contains_key(file)
    }
}

fn home() -> PathBuf {
    PathBuf::from("/home")
}

/// A file below `.ssh`, with `/` between its folders.
fn in_ssh(name: &str) -> PathBuf {
    let mut path = home().join(".ssh");
    path.extend(name.split('/'));
    path
}

fn read(config: &str, more: &[(&str, &str)]) -> io::Result<SshImport> {
    let mut files = Fake::default();
    files.0.insert(in_ssh("config"), config.to_owned());
    for (name, text) in more {
        files.0.insert(in_ssh(name), (*text).to_owned());
    }
    let account = LocalAccount {
        home: home(),
        user: "Kiran".into(),
    };
    read_ssh_config(&in_ssh("config"), &account, &files)
}

fn config(text: &str) -> SshImport {
    read(text, &[]).unwrap()
}

fn server<'a>(import: &'a SshImport, name: &str) -> &'a ServerProfile {
    let mut all = import.servers.iter().map(|found| &found.profile);
    all.find(|profile| profile.name == name).expect(name)
}

/// The names on the way to `name`, the jump hosts first.
fn way(import: &SshImport, name: &str) -> Vec<String> {
    let mut next = Some(server(import, name));
    let mut way = Vec::new();
    while let Some(profile) = next {
        way.insert(0, profile.address());
        let jump = profile.jump.as_ref();
        next = jump.map(|id| {
            let mut all = import.servers.iter().map(|found| &found.profile);
            all.find(|one| one.id == *id).expect("a jump host")
        });
    }
    way
}

fn names(import: &SshImport) -> Vec<&str> {
    let all = import.servers.iter();
    all.map(|found| found.profile.name.as_str()).collect()
}

fn left_out(import: &SshImport) -> Vec<(&str, LeftOutReason)> {
    let all = import.left_out.iter();
    all.map(|one| (one.name.as_str(), one.reason.clone()))
        .collect()
}

#[test]
fn every_name_without_a_pattern_is_a_server_and_the_first_value_wins() {
    let import = config(
        "User first\n\
         Host web web-alt *.lan !secret\n  HostName web.test\n  Port 2222\n\
         Host web\n  HostName other.test\n  User second\n\
         Host *\n  Port 22\n  User last\n",
    );

    assert_eq!(names(&import), ["web", "web-alt"]);
    assert_eq!(server(&import, "web").address(), "first@web.test:2222");
    assert_eq!(server(&import, "web").protocol, crate::Protocol::Sftp);
}

#[test]
fn what_is_not_said_is_taken_as_ssh_takes_it() {
    let import = config("Host box\nHost node\n  HostName %h.internal.test\n");

    assert_eq!(server(&import, "box").address(), "Kiran@box");
    assert_eq!(server(&import, "node").host, "node.internal.test");
}

#[test]
fn quotes_equal_signs_and_comments_are_read() {
    let import = config(
        "# Host commented\n\
         HOST=\"box\" # the one below the desk\n  hostname = box.test\n  User=\"a b\"\n",
    );

    assert_eq!(names(&import), ["box"]);
    assert_eq!(server(&import, "box").address(), "a b@box.test");
}

#[test]
fn included_files_count_where_they_are_included() {
    let import = read(
        "Include config.d/*.conf missing\n\
         Host web\n  Include ~/.ssh/web\n\
         Host web db\n  User everyone\n",
        &[
            ("config.d/b.conf", "Host db\n  HostName db.test\n"),
            ("config.d/a.conf", "Host web\n  HostName web.test\n"),
            ("config.d/notes.txt", "Host nothing\n"),
            // Its block ends with the file, and the one around it goes on.
            ("web", "Port 2222\nHost db\n  Port 9\n"),
        ],
    )
    .unwrap();

    assert_eq!(names(&import), ["web", "db"]);
    assert_eq!(server(&import, "web").address(), "everyone@web.test:2222");
    assert_eq!(server(&import, "db").address(), "everyone@db.test");
}

#[test]
fn a_file_that_includes_itself_ends_with_an_error() {
    let outcome = read("Include config\n", &[]);

    assert!(outcome.is_err_and(|error| error.to_string().contains("nested")));
}

#[test]
fn the_first_named_key_that_exists_is_taken() {
    let import = read(
        "Host box\n  HostName box.test\n\
         \x20 IdentityFile ~/.ssh/gone\n  IdentityFile %d/.ssh/keys/%h\n  IdentityFile ~/.ssh/spare\n\
         Host quoted\n  IdentityFile \"~\\.ssh\\spare\"\n\
         Host off\n  IdentityFile none\n",
        &[
            ("keys/box.test", "key"),
            ("spare", "key"),
            ("id_rsa", "key"),
        ],
    )
    .unwrap();

    let key = |name| Login::KeyFile { path: in_ssh(name) };
    assert_eq!(server(&import, "box").login, key("keys/box.test"));
    assert_eq!(server(&import, "quoted").login, key("spare"));
    assert_eq!(server(&import, "off").login, Login::Password);
}

#[test]
fn without_a_named_key_the_usual_ones_are_tried_and_then_the_password() {
    let with = read("Host box\n", &[("id_rsa", "key"), ("id_ed25519", "key")]).unwrap();
    let without = config("Host box\n  IdentityFile ~/.ssh/gone\n");

    let usual = Login::KeyFile {
        path: in_ssh("id_ed25519"),
    };
    assert_eq!(server(&with, "box").login, usual);
    assert_eq!(server(&without, "box").login, Login::Password);
}

#[test]
fn proxy_jump_leads_to_the_entry_of_that_name() {
    let import = config(
        "Host inside\n  ProxyJump door\n\
         Host door\n  HostName door.test\n  User keeper\n\
         Host free\n  ProxyJump none\n  ProxyJump door\n",
    );

    // The jump host stands first, whatever the file says.
    assert_eq!(names(&import), ["door", "inside", "free"]);
    assert_eq!(way(&import, "inside"), ["keeper@door.test", "Kiran@inside"]);
    assert_eq!(way(&import, "free"), ["Kiran@free"]);
}

#[test]
fn an_address_as_jump_host_becomes_a_server_of_its_own_once() {
    let import = config(
        "Host one\n  ProxyJump admin@gate.test:2200\n\
         Host two\n  ProxyJump ssh://admin@gate.test:2200\n",
    );

    assert_eq!(names(&import), ["gate.test", "one", "two"]);
    assert_eq!(way(&import, "two"), ["admin@gate.test:2200", "Kiran@two"]);
}

#[test]
fn a_list_of_jump_hosts_is_passed_in_its_order() {
    let import = config(
        "Host far\n  ProxyJump door,root@hall,[fe80::1]:2022\n\
         Host door\n  HostName door.test\n",
    );

    let expected = [
        "Kiran@door.test",
        "root@hall",
        "Kiran@fe80::1:2022",
        "Kiran@far",
    ];
    assert_eq!(way(&import, "far"), expected);
}

#[test]
fn an_entry_with_another_account_or_way_is_a_further_server() {
    let import = config(
        "Host door\n  HostName door.test\n  User keeper\n\
         Host root-way\n  ProxyJump root@door\n",
    );

    assert_eq!(
        way(&import, "root-way"),
        ["root@door.test", "Kiran@root-way"]
    );
    assert_eq!(import.servers.len(), 3);
}

#[test]
fn what_sluice_cannot_do_is_left_out_with_the_reason() {
    let import = config(
        "Host cloud\n  ProxyCommand aws ssm start-session %h\n  ProxyJump door\n\
         Host behind\n  ProxyJump cloud\n\
         Host round\n  ProxyJump about\n\
         Host about\n  ProxyJump round\n\
         Host odd\n  Port ssh\n\
         Host door\n",
    );

    assert_eq!(names(&import), ["door"]);
    let expected = [
        ("cloud", LeftOutReason::ProxyCommand),
        ("behind", LeftOutReason::Jump("cloud".into())),
        ("round", LeftOutReason::Circle),
        ("about", LeftOutReason::Circle),
        ("odd", LeftOutReason::Port),
    ];
    assert_eq!(left_out(&import), expected);
}

#[test]
fn a_jump_host_for_all_has_to_leave_itself_out() {
    let all = config("Host door box\nHost *\n  ProxyJump door\n");
    let others = config("Host door box\nHost * !door\n  ProxyJump door\n");

    assert!(all.servers.is_empty());
    assert_eq!(way(&others, "box"), ["Kiran@door", "Kiran@box"]);
}

#[test]
fn only_a_match_block_that_could_change_something_leaves_an_entry_out() {
    let import = config(
        "Host set\n  HostName set.corp\n  User me\n\
         Host bare\n  HostName bare.corp\n\
         Match host *.corp\n  User worker\n\
         Match originalhost other exec \"test -f x\"\n  Port 9\n\
         Host open.corp\n\
         Host free\n\
         Match all\n  Port 2222\n",
    );

    // `set` has its user before the block, so the block cannot change it.
    let expected = [
        ("bare", LeftOutReason::Match),
        ("open.corp", LeftOutReason::Match),
    ];
    assert_eq!(left_out(&import), expected);
    assert_eq!(server(&import, "set").address(), "me@set.corp:2222");
    assert_eq!(server(&import, "free").address(), "Kiran@free:2222");
}

#[test]
fn a_match_block_behind_the_settings_changes_nothing() {
    let import = config("Host set\n  User me\nMatch exec true\n  User other\n  Compression yes\n");

    assert_eq!(server(&import, "set").address(), "me@set");
}

#[test]
fn the_disk_reads_what_notepad_saves_and_lists_only_files() {
    let folder = std::env::temp_dir().join(format!("sluice-ssh-{}", crate::unique_id()));
    fs::create_dir_all(folder.join("inner")).unwrap();
    fs::write(
        folder.join("config"),
        b"\xef\xbb\xbf# f\xfcr mich\nHost a\n",
    )
    .unwrap();

    let text = DiskFiles.read(&folder.join("config")).unwrap();
    let names = DiskFiles.list(&folder).unwrap();
    let there = DiskFiles.is_file(&folder.join("config"));
    fs::remove_dir_all(&folder).unwrap();

    assert!(text.starts_with('#') && text.ends_with("Host a\n"));
    assert_eq!(names, ["config"]);
    assert!(there);
}

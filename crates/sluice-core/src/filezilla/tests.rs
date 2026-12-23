//! Import with a made up server list.

use std::path::PathBuf;

use secrecy::ExposeSecret;

use super::*;

const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<FileZilla3 version="3.69.0" platform="windows">
  <Servers>
    <Folder expanded="1">Kunden
      <Server>
        <Host>shop.example.net</Host><Port>2022</Port><Protocol>1</Protocol>
        <Logontype>1</Logontype><User>shop</User>
        <Pass encoding="base64">cCZzczx3</Pass>
        <Name>Shop &amp; Blog</Name>
        <LocalDir>C:\Projekte\shop</LocalDir>
        <RemoteDir>1 0 3 var 3 www</RemoteDir>
        <Bookmark><Name>logs</Name><RemoteDir>1 0 4 logs</RemoteDir></Bookmark>
      </Server>
    </Folder>
    <Server>
      <Host>key.example.net</Host><Protocol>1</Protocol><Logontype>5</Logontype>
      <User>deploy</User><Keyfile>C:\keys\deploy.ppk</Keyfile>
    </Server>
    <Server>
      <Host>old.example.net</Host><Protocol>6</Protocol><Logontype>1</Logontype>
      <User>old</User><Pass encoding="crypt" pubkey="x">AAAA</Pass><Name>Alt</Name>
    </Server>
    <Server><Host>bucket</Host><Protocol>9</Protocol></Server>
    <Server><Host>implicit.example.net</Host><Protocol>3</Protocol></Server>
  </Servers>
</FileZilla3>"#;

fn import() -> Import {
    parse_sitemanager(SAMPLE).unwrap()
}

#[test]
fn finds_servers_in_folders_and_counts_what_it_skips() {
    let found = import();
    let names: Vec<_> = found
        .servers
        .iter()
        .map(|server| server.profile.name.as_str())
        .collect();
    assert_eq!(names, ["Shop & Blog", "key.example.net", "Alt"]);
    assert_eq!(found.skipped, 2, "a bucket and implicit FTPS");
}

#[test]
fn takes_over_address_folders_and_password() {
    let shop = &import().servers[0];
    let profile = &shop.profile;
    assert_eq!(profile.address(), "shop@shop.example.net:2022");
    assert_eq!(profile.protocol, Protocol::Sftp);
    assert_eq!(profile.remote_dir.as_deref(), Some("/var/www"));
    assert_eq!(profile.local_dir, Some(PathBuf::from(r"C:\Projekte\shop")));
    let password = shop.password.as_ref().map(ExposeSecret::expose_secret);
    assert_eq!(password, Some("p&ss<w"));
}

#[test]
fn takes_over_a_key_file_without_a_password() {
    let key = &import().servers[1];
    let path = PathBuf::from(r"C:\keys\deploy.ppk");
    assert_eq!(key.profile.login, Login::KeyFile { path });
    assert_eq!(key.profile.port, 22);
    assert!(key.password.is_none());
}

#[test]
fn a_master_password_leaves_the_password_behind() {
    let old = &import().servers[2];
    assert!(old.locked);
    assert!(old.password.is_none());
    assert_eq!(old.profile.protocol, Protocol::Ftp);
}

#[test]
fn passwords_do_not_show_up_in_debug_output() {
    assert!(!format!("{:?}", import()).contains("p&ss"));
}

#[test]
fn other_files_are_refused() {
    assert!(parse_sitemanager("<html></html>").is_err());
    assert!(parse_sitemanager("<FileZilla3><Server>").is_err());
}

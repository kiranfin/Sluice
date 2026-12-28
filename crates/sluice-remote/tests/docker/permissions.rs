//! Changing rights on all four servers: the content of folders, and links, whose targets stay
//! as they are wherever the server shows that they are links.

use std::sync::Arc;

use sluice_core::{ModeChange, RemotePath};
use sluice_remote::{Inside, ModeJob, ModeReport, ModeRun, RemoteFs};

use crate::account::{Account, PLAIN, PROFTPD, PUREFTPD, VSFTPD};
use crate::support::Sandbox;
use crate::test_server;

fn octal(text: &str) -> ModeChange {
    ModeChange::from_octal(text).expect("a mode")
}

/// 750 for the picked entries and the folders inside, 640 for the files inside.
async fn change(files: &dyn RemoteFs, folder: &RemotePath, names: &[&str]) -> ModeReport {
    let job = ModeJob {
        folder: folder.clone(),
        names: names.iter().map(|&name| name.to_owned()).collect(),
        picked: octal("750"),
        inside: Some(Inside {
            folders: octal("750"),
            files: octal("640"),
        }),
    };
    let run = Arc::new(ModeRun::default());
    files.set_permissions(job, run).await.expect("change")
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn ftp_servers_change_the_content_and_leave_link_targets() {
    for server in [VSFTPD, PROFTPD, PLAIN] {
        let account = Account::new(server).await;
        account.shell(
            "mkdir -p keep site/sub && echo safe > keep/file && echo page > site/sub/page \
             && chmod 700 keep && chmod 600 keep/file \
             && ln -s ../keep/file site/file-link && ln -s ../keep site/folder-link \
             && ln -s ../../keep/file site/sub/deep-link && ln -s keep/file shortcut",
        );

        let names = ["site", "shortcut"];
        let report = change(account.files.as_ref(), &account.folder, &names).await;

        let service = server.service;
        let modes = account.shell("stat -c %a site site/sub site/sub/page keep keep/file");
        assert_eq!(modes, "750\n750\n640\n700\n600", "{service}");
        assert!(report.missed.is_empty(), "{service}: {:?}", report.missed);
        assert_eq!((report.changed, report.links), (3, 4), "{service}");
    }
}

/// Pure-FTPd with `-b` answers about a link to a file exactly as about a file, so only the
/// links to folders can be left out there.
#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn pure_ftpd_shows_only_links_to_folders() {
    let account = Account::new(PUREFTPD).await;
    account.shell(
        "mkdir keep site && echo safe > keep/file && chmod 700 keep && chmod 600 keep/file \
         && ln -s ../keep site/folder-link && ln -s ../keep/file site/file-link",
    );

    let report = change(account.files.as_ref(), &account.folder, &["site"]).await;

    assert_eq!((report.changed, report.links), (2, 1));
    assert_eq!(account.shell("stat -c %a keep"), "700");
    // The target of the link that looks like a file is changed with it.
    assert_eq!(account.shell("stat -c %a keep/file"), "640");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn sftp_changes_the_content_and_leaves_link_targets() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let folder = |name: &str| server.folder.join(name).expect("name");
    let (keep, site) = (folder("keep"), folder("site"));
    let sub = site.join("sub").expect("name");
    for made in [&keep, &sub] {
        server
            .files
            .make_folder(made.clone())
            .await
            .expect("folder");
    }
    let source = server.local.file("page", b"safe");
    let kept = keep.join("file").expect("name");
    for to in [kept.clone(), sub.join("page").expect("name")] {
        let job = Sandbox::upload(&source, &to);
        let control = Arc::default();
        server.files.transfer(job, control).await.expect("upload");
    }
    server.chmod(&kept, 0o600).await;
    server.chmod(&keep, 0o700).await;
    server
        .link(&site.join("file-link").expect("name"), &kept)
        .await;
    server
        .link(&sub.join("folder-link").expect("name"), &keep)
        .await;
    server.link(&folder("shortcut"), &kept).await;

    let names = ["site", "shortcut"];
    let report = change(server.files.as_ref(), &server.folder, &names).await;

    let session = server.session().await;
    let mut modes = Vec::new();
    for path in [&site, &sub, &sub.join("page").expect("name"), &keep, &kept] {
        let attributes = session.metadata(path.as_str()).await.expect("stat");
        modes.push(attributes.permissions.expect("mode") & 0o7777);
    }
    assert_eq!(modes, [0o750, 0o750, 0o640, 0o700, 0o600]);
    assert!(report.missed.is_empty(), "{:?}", report.missed);
    assert_eq!((report.changed, report.links), (3, 3));
}

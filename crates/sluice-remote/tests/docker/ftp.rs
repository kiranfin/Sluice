//! FTPS and FTP against the Docker vsftpd, `ProFTPD` and Pure-FTPd servers.
//!
//! Start them with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

use std::{fs, path::Path, sync::Arc, time::UNIX_EPOCH};

use crate::account::{ALL, Account, PROFTPD, PUREFTPD, VSFTPD, password};
use crate::support::{Sandbox, pattern};
use sluice_core::{EntryKind, HostKey};
use sluice_remote::{
    Connector, Control, Identity, Job, NetworkConnector, Questions, RemoteError, Replace, Skip,
    Writing, plan_download,
};

fn modified(path: &Path) -> u64 {
    let time = fs::metadata(path).expect("file").modified().expect("time");
    time.duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_round_trip_keeps_content_time_and_permissions() {
    for server in ALL {
        let account = Account::new(server).await;
        let content = pattern(3 * 1024 * 1024);
        let source = account.local.file("site.bin", &content);
        let target = account.path("site.bin");
        account
            .upload(&source, &target)
            .await
            .expect("first upload");
        account.shell("chmod 640 site.bin");

        let receipt = account
            .upload(&source, &target)
            .await
            .expect("second upload");
        let back = account.local.0.join("back.bin");
        let download = Job::Download {
            from: target.clone(),
            to: back.clone(),
            root: false,
        };
        account.run(download).await.expect("download");

        let service = server.service;
        assert_eq!(receipt.local, receipt.server, "{service} kept the time");
        assert_eq!(fs::read(&back).expect("downloaded"), content);
        assert_eq!(modified(&back), modified(&source), "{service}");
        assert_eq!(account.shell("stat -c %a site.bin"), "640", "{service}");
        assert_eq!(account.names(&account.folder).await, ["site.bin"]);
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn names_with_spaces_brackets_and_dots_arrive_as_they_are() {
    for server in ALL {
        let account = Account::new(server).await;
        let folder = account.path("a [1] folder");
        account
            .files
            .make_folder(folder.clone())
            .await
            .expect("folder");
        for name in [".env", "my file (1).txt"] {
            let source = account.local.file(name, b"content");
            let target = folder.join(name).expect("name");
            account.upload(&source, &target).await.expect("upload");
        }

        let entries = account.entries(&folder).await;

        let seen: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.hidden))
            .collect();
        assert_eq!(
            seen,
            [(".env", true), ("my file (1).txt", false)],
            "{}",
            server.service
        );
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn cancelling_mid_upload_leaves_no_trace() {
    for server in ALL {
        let account = Account::new(server).await;
        let source = account.local.file("big.bin", &pattern(64 * 1024 * 1024));
        let target = account.path("big.bin");
        let control = Arc::new(Control::default());

        let job = Sandbox::upload(&source, &target);
        let transfer = tokio::spawn(account.files.transfer(job, Arc::clone(&control)));
        while control.progress().0 == 0 {
            tokio::task::yield_now().await;
        }
        control.cancel();
        let result = transfer.await.expect("task");

        assert!(matches!(result, Err(RemoteError::Cancelled)), "{result:?}");
        assert_eq!(account.names(&account.folder).await, [""; 0]);
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_read_only_folder_asks_for_direct_writing() {
    for server in ALL {
        let account = Account::new(server).await;
        let source = account.local.file("app.conf", b"new");
        let target = account.path("app.conf");
        account.upload(&source, &target).await.expect("upload");
        account.shell("chmod 500 .");

        let refused = account.upload(&source, &target).await;
        let direct = Job::Upload {
            from: source.clone(),
            to: target.clone(),
            writing: Writing::Direct,
            replace: Replace::Any,
            keep: None,
        };
        let written = account.run(direct).await;
        account.shell("chmod 700 .");

        assert!(
            matches!(refused, Err(RemoteError::NeedsDirectWrite(_))),
            "{}: {refused:?}",
            server.service
        );
        written.expect("direct upload");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn renaming_refuses_a_name_that_is_taken() {
    for server in ALL {
        let account = Account::new(server).await;
        account.shell("echo one > one && echo two > two");

        let taken = account
            .files
            .rename(account.path("one"), account.path("two"))
            .await;
        account
            .files
            .rename(account.path("one"), account.path("three"))
            .await
            .expect("free name");

        assert!(matches!(taken, Err(RemoteError::AlreadyExists)));
        assert_eq!(account.shell("cat two three"), "two\none");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn links_are_shown_and_deleting_does_not_follow_them() {
    for server in ALL {
        let account = Account::new(server).await;
        account.shell(
            "mkdir keep doomed && echo safe > keep/file \
             && ln -s ../keep doomed/folder-link && ln -s ../keep/file doomed/file-link",
        );

        let entries = account.entries(&account.path("doomed")).await;
        account
            .files
            .delete(account.path("doomed"))
            .await
            .expect("delete");

        let seen: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.kind, e.link))
            .collect();
        assert_eq!(
            seen,
            [
                ("file-link", EntryKind::File, true),
                ("folder-link", EntryKind::Folder, true)
            ],
            "{}",
            server.service
        );
        assert_eq!(account.shell("cat keep/file"), "safe", "{}", server.service);
        assert_eq!(account.shell("ls"), "keep", "{}", server.service);
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn links_shown_as_folders_are_never_entered() {
    let account = Account::new(PUREFTPD).await;
    account.shell(
        "mkdir keep doomed && echo safe > keep/file \
         && ln -s ../keep doomed/way && ln -s . doomed/loop",
    );
    let doomed = account.path("doomed");
    let shown = account.entries(&doomed).await;
    assert!(
        shown
            .iter()
            .all(|entry| entry.kind == EntryKind::Folder && !entry.link),
        "the server hides that these are links: {shown:?}"
    );

    let picked = account.entries(&account.folder).await;
    let into = account.local.0.clone();
    let plan = plan_download(account.files.as_ref(), account.folder.clone(), picked, into);
    let skipped = plan.await.expect("plan").skipped;
    account.files.delete(doomed).await.expect("delete");

    assert!(skipped.iter().all(|(_, why)| *why == Skip::LinkedFolder));
    assert_eq!(skipped.len(), 2);
    assert_eq!(account.shell("cat keep/file"), "safe");
    assert_eq!(account.names(&account.folder).await, ["keep"]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_unknown_certificate_is_told_and_a_changed_one_blocks_the_login() {
    let connector = NetworkConnector::new().expect("network threads");
    for server in [VSFTPD, PROFTPD] {
        let identity = connector
            .identify(server.target(), None)
            .await
            .expect("identity");
        let other = Identity::Key(HostKey {
            algorithm: HostKey::CERTIFICATE.into(),
            fingerprint: "AB:CD".into(),
        });
        // A wrong password as well: had it been sent, the error would be `AuthRejected`.
        let blocked = connector
            .connect(
                server.target(),
                other,
                password("wrong"),
                Questions::nobody(),
            )
            .await;
        let rejected = connector
            .connect(
                server.target(),
                identity.clone(),
                password("wrong"),
                Questions::nobody(),
            )
            .await;

        assert!(matches!(identity, Identity::Key(key) if key.is_certificate()));
        assert!(matches!(blocked, Err(RemoteError::HostKeyChanged { .. })));
        assert!(matches!(rejected, Err(RemoteError::AuthRejected)));
    }
}

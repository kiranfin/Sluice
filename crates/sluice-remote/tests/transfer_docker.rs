//! Transfers and folder changes against the Docker OpenSSH server.
//!
//! Start it with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

#![allow(clippy::expect_used, reason = "a failing helper fails the test")]

#[path = "../../../tests/servers/test_server.rs"]
mod test_server;

mod support;

use std::{fs, sync::Arc, time::UNIX_EPOCH};

use sluice_core::{Entry, EntryKind, RemotePath};
use sluice_remote::russh_sftp::protocol::FileAttributes;
use sluice_remote::{Control, Job, Receipt, RemoteError, RemoteFs, Replace};
use support::{Proxy, Sandbox, pattern};

async fn run(files: &Arc<dyn RemoteFs>, job: Job) -> Result<Receipt, RemoteError> {
    files.transfer(job, Arc::new(Control::default())).await
}

async fn names(files: &Arc<dyn RemoteFs>, folder: &RemotePath) -> Vec<String> {
    let entries = files.list(folder.clone()).await.expect("listing");
    let mut names: Vec<String> = entries.into_iter().map(|entry| entry.name).collect();
    names.sort();
    names
}

fn modified(path: &std::path::Path) -> u64 {
    let time = fs::metadata(path).expect("file").modified().expect("time");
    time.duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_round_trip_keeps_content_time_and_permissions() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let content = pattern(3 * 1024 * 1024);
    let source = server.local.file("site.bin", &content);
    let target = server.folder.join("site.bin").expect("name");
    run(&server.files, Sandbox::upload(&source, &target))
        .await
        .expect("first upload");
    let mode = FileAttributes {
        permissions: Some(0o640),
        ..FileAttributes::empty()
    };
    let session = server.session().await;
    session
        .set_metadata(target.as_str(), mode)
        .await
        .expect("chmod");

    let receipt = run(&server.files, Sandbox::upload(&source, &target))
        .await
        .expect("second upload");
    let back = server.local.0.join("back.bin");
    let download = Job::Download {
        from: target.clone(),
        to: back.clone(),
    };
    run(&server.files, download).await.expect("download");

    assert_eq!(receipt.local, receipt.server, "the server kept the time");
    assert_eq!(fs::read(&back).expect("downloaded"), content);
    assert_eq!(modified(&back), modified(&source));
    let kept = session.metadata(target.as_str()).await.expect("stat");
    assert_eq!(kept.permissions.map(|mode| mode & 0o777), Some(0o640));
    assert_eq!(names(&server.files, &server.folder).await, ["site.bin"]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_cut_connection_mid_upload_is_resumed() {
    // Cuts one connection after it has sent this much.
    let proxy = Proxy::cutting_after(20 * 1024 * 1024).await;
    let server = Sandbox::new(proxy.port).await;
    let content = pattern(32 * 1024 * 1024);
    let source = server.local.file("big.bin", &content);
    let target = server.folder.join("big.bin").expect("name");

    run(&server.files, Sandbox::upload(&source, &target))
        .await
        .expect("upload despite the cut");

    assert!(proxy.has_cut(), "the test did not interrupt anything");
    let back = server.local.0.join("back.bin");
    let download = Job::Download {
        from: target,
        to: back.clone(),
    };
    run(&server.files, download).await.expect("download");
    assert_eq!(fs::read(back).expect("downloaded"), content);
    assert_eq!(names(&server.files, &server.folder).await, ["big.bin"]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn cancelling_mid_upload_leaves_no_trace() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let source = server.local.file("big.bin", &pattern(64 * 1024 * 1024));
    let target = server.folder.join("big.bin").expect("name");
    let control = Arc::new(Control::default());

    let transfer = server
        .files
        .transfer(Sandbox::upload(&source, &target), Arc::clone(&control));
    let transfer = tokio::spawn(transfer);
    while control.progress().0 == 0 {
        tokio::task::yield_now().await;
    }
    control.cancel();
    let result = transfer.await.expect("task");

    assert!(matches!(result, Err(RemoteError::Cancelled)), "{result:?}");
    assert_eq!(names(&server.files, &server.folder).await, [""; 0]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_read_only_folder_asks_for_direct_writing() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let source = server.local.file("app.conf", b"new");
    let target = server.folder.join("app.conf").expect("name");
    run(&server.files, Sandbox::upload(&source, &target))
        .await
        .expect("upload");
    server.chmod(&server.folder, 0o500).await;

    let refused = run(&server.files, Sandbox::upload(&source, &target)).await;
    let direct = Job::Upload {
        from: source.clone(),
        to: target.clone(),
        direct: true,
        replace: Replace::Any,
    };
    let written = run(&server.files, direct).await;
    server.chmod(&server.folder, 0o700).await;

    assert!(
        matches!(refused, Err(RemoteError::NeedsDirectWrite)),
        "{refused:?}"
    );
    written.expect("direct write");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_server_file_that_changed_meanwhile_is_not_replaced() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let source = server.local.file("app.conf", b"first");
    let target = server.folder.join("app.conf").expect("name");
    let seen = run(&server.files, Sandbox::upload(&source, &target))
        .await
        .expect("upload")
        .server;
    let guarded = |content: &[u8]| Job::Upload {
        from: server.local.file("app.conf", content),
        to: target.clone(),
        direct: false,
        replace: Replace::Only(seen),
    };
    run(&server.files, guarded(b"someone else"))
        .await
        .expect("the file is as last seen");

    let refused = run(&server.files, guarded(b"mine")).await;

    assert!(
        matches!(refused, Err(RemoteError::Changed(Some(found))) if found.size == 12),
        "{refused:?}"
    );
    assert_eq!(names(&server.files, &server.folder).await, ["app.conf"]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn renaming_refuses_an_existing_name() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let source = server.local.file("a", b"a");
    let (a, b) = (
        server.folder.join("a").expect("name"),
        server.folder.join("b").expect("name"),
    );
    run(&server.files, Sandbox::upload(&source, &a))
        .await
        .expect("upload");
    server.files.make_folder(b.clone()).await.expect("folder");

    let result = server.files.rename(a.clone(), b).await;

    assert!(matches!(result, Err(RemoteError::AlreadyExists)));
    let c = server.folder.join("c").expect("name");
    server.files.rename(a, c).await.expect("rename");
    assert_eq!(names(&server.files, &server.folder).await, ["b", "c"]);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn deleting_a_folder_does_not_follow_links() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let keep = server.folder.join("keep").expect("name");
    let site = server.folder.join("site").expect("name");
    let source = server.local.file("precious", b"x");
    let precious = keep.join("precious").expect("name");
    server.files.make_folder(keep.clone()).await.expect("keep");
    server
        .files
        .make_folder(site.join("sub").expect("name"))
        .await
        .expect("site");
    run(&server.files, Sandbox::upload(&source, &precious))
        .await
        .expect("upload");
    let link = site.join("sub").expect("name").join("way").expect("name");
    server.link(&link, &keep).await;
    let listed = server
        .files
        .list(site.join("sub").expect("name"))
        .await
        .expect("listing");
    let shown = listed.first().map(|entry| (entry.kind, entry.link));
    assert_eq!(shown, Some((EntryKind::Folder, true)));

    server.files.delete(site).await.expect("delete");

    assert_eq!(names(&server.files, &server.folder).await, ["keep"]);
    let kept: Vec<Entry> = server.files.list(keep).await.expect("listing");
    assert_eq!(kept.len(), 1);
}

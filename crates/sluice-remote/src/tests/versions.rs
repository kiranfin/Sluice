//! What an upload saves of the file it replaces.

use std::{fs, path::Path};

use sluice_core::{ServerId, Store, Vault, VersionRules};

use super::{Job, Memory, RemoteError, Replace, TempFolder, path, pattern, run};
use crate::{DirectWrite, Keep, Unkept, Writing};

/// Larger than the part that is written again when resuming.
const LARGE: usize = 8 * 1024 * 1024;
const OLD: &[u8] = b"what the server had";

/// Keeps into a data folder inside `folder`.
fn keep(folder: &TempFolder) -> Keep {
    Keep {
        vault: Vault::new(Store::new(folder.0.join("data"))),
        server: ServerId("test".into()),
        rules: VersionRules::default(),
    }
}

fn upload(from: &Path, to: &str, direct: bool, keep: &Keep) -> Job {
    Job::Upload {
        from: from.to_owned(),
        to: path(to),
        writing: if direct {
            Writing::Direct
        } else {
            Writing::Beside
        },
        replace: Replace::Any,
        keep: Some(keep.clone()),
    }
}

/// The contents of the versions of the file at `to`, the newest first.
fn versions(keep: &Keep, to: &str) -> Vec<Vec<u8>> {
    let list = keep.vault.list().unwrap();
    list.of(&keep.server, to)
        .map(|one| fs::read(keep.vault.content(one)).unwrap())
        .collect()
}

#[tokio::test]
async fn an_upload_keeps_the_file_it_replaces() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/index.html", OLD);
    let keep = keep(&folder);
    let source = folder.file("index.html", b"new content");

    let job = upload(&source, "/index.html", false, &keep);
    let receipt = run(&server, job).await.unwrap();

    assert_eq!(receipt.unkept, None);
    assert_eq!(server.data("/index.html").unwrap(), b"new content");
    assert_eq!(versions(&keep, "/index.html"), [OLD]);
}

#[tokio::test]
async fn a_new_file_replaces_nothing() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let keep = keep(&folder);
    let source = folder.file("a", b"new");

    let receipt = run(&server, upload(&source, "/a", false, &keep))
        .await
        .unwrap();

    assert_eq!(receipt.unkept, None);
    assert!(keep.vault.list().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_interrupted_upload_keeps_the_true_old_file_once() {
    for direct in [false, true] {
        let (server, folder) = (Memory::new(), TempFolder::new());
        server.file("/big.bin", OLD);
        let keep = keep(&folder);
        let content = pattern(LARGE);
        let source = folder.file("big.bin", &content);
        server.state().cut_after = Some(LARGE / 2);

        let job = upload(&source, "/big.bin", direct, &keep);
        run(&server, job).await.unwrap();

        assert!(server.state().dials > 0, "the connection was lost");
        assert_eq!(server.data("/big.bin").unwrap(), content);
        assert_eq!(versions(&keep, "/big.bin"), [OLD], "direct: {direct}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_connection_lost_while_saving_the_old_file_is_tried_again() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let old = pattern(LARGE);
    server.file("/big.bin", &old);
    let keep = keep(&folder);
    let source = folder.file("big.bin", b"new");
    server.state().cut_after = Some(LARGE / 2);

    let job = upload(&source, "/big.bin", true, &keep);
    run(&server, job).await.unwrap();

    assert_eq!(server.data("/big.bin").unwrap(), b"new");
    assert_eq!(versions(&keep, "/big.bin"), [old]);
}

#[tokio::test]
async fn writing_directly_after_the_question_keeps_one_version() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/app.conf", OLD);
    server.state().closed.insert("/".into());
    let keep = keep(&folder);
    let source = folder.file("app.conf", b"new");

    let refused = run(&server, upload(&source, "/app.conf", false, &keep)).await;
    assert!(matches!(
        refused,
        Err(RemoteError::NeedsDirectWrite(DirectWrite::ClosedFolder))
    ));
    run(&server, upload(&source, "/app.conf", true, &keep))
        .await
        .unwrap();

    assert_eq!(versions(&keep, "/app.conf"), [OLD]);
}

#[tokio::test]
async fn a_version_of_a_link_holds_what_it_leads_to() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.folder("/releases");
    server.file("/releases/app.conf", OLD);
    server.link("/app.conf", "/releases/app.conf");
    let keep = keep(&folder);
    let source = folder.file("app.conf", b"new");

    run(&server, upload(&source, "/app.conf", false, &keep))
        .await
        .unwrap();

    assert_eq!(versions(&keep, "/app.conf"), [OLD]);
}

#[tokio::test]
async fn a_file_over_the_limit_is_replaced_without_a_version() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/big.bin", &pattern(2 * 1024 * 1024));
    let mut keep = keep(&folder);
    keep.rules.largest_mb = 1;
    let source = folder.file("big.bin", b"new");

    let job = upload(&source, "/big.bin", false, &keep);
    let receipt = run(&server, job).await.unwrap();

    assert_eq!(receipt.unkept, Some(Unkept::TooLarge(1)));
    assert_eq!(server.data("/big.bin").unwrap(), b"new");
    assert!(keep.vault.list().unwrap().is_empty());
}

#[tokio::test]
async fn a_file_the_server_does_not_hand_out_is_replaced_and_said_so() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/secret", OLD);
    server.state().secret.insert("/secret".into());
    let keep = keep(&folder);
    let source = folder.file("secret", b"new");

    let job = upload(&source, "/secret", false, &keep);
    let receipt = run(&server, job).await.unwrap();

    assert_eq!(receipt.unkept, Some(Unkept::Unreadable));
    assert_eq!(server.data("/secret").unwrap(), b"new");
}

#[tokio::test]
async fn an_upload_stops_where_this_pc_cannot_store_the_old_file() {
    for direct in [false, true] {
        let (server, folder) = (Memory::new(), TempFolder::new());
        server.file("/a", OLD);
        let keep = keep(&folder);
        // A file where the folder of the versions belongs.
        folder.file("data/versions", b"in the way");
        let source = folder.file("a", b"new");

        let result = run(&server, upload(&source, "/a", direct, &keep)).await;

        assert!(matches!(result, Err(RemoteError::NoVersion(_))));
        assert_eq!(server.data("/a").unwrap(), OLD);
        assert_eq!(server.paths(), ["/", "/a"]);
    }
}

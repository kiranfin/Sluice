//! What an upload saves of the file it replaces, on all test servers.
//!
//! Start them with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

use std::{fs, path::PathBuf, sync::Arc};

use sluice_core::{RemotePath, ServerId, Store, Vault, VersionRules};
use sluice_remote::{Control, Job, Keep, RemoteFs, Replace, Writing};

use crate::account::{ALL, Account, PUREFTPD};
use crate::support::{Proxy, Sandbox, TempFolder, pattern};

const MEGABYTE: usize = 1024 * 1024;

/// Keeps into a data folder inside `folder`.
fn keep(folder: &TempFolder) -> Keep {
    Keep {
        vault: Vault::new(Store::new(folder.0.join("data"))),
        server: ServerId("test".into()),
        rules: VersionRules::default(),
    }
}

/// The content files of the versions of the file at `path`, the newest first.
fn versions(keep: &Keep, path: &RemotePath) -> Vec<PathBuf> {
    let list = keep.vault.list().expect("list");
    list.of(&keep.server, path.as_str())
        .map(|one| keep.vault.content(one))
        .collect()
}

fn content(path: &PathBuf) -> Vec<u8> {
    fs::read(path).expect("file")
}

async fn run(files: &Arc<dyn RemoteFs>, job: Job) {
    let done = files.transfer(job, Arc::new(Control::default())).await;
    done.expect("transfer");
}

/// What the server holds at `path`.
async fn there(files: &Arc<dyn RemoteFs>, path: &RemotePath, local: &TempFolder) -> Vec<u8> {
    let back = local.0.join("back.bin");
    let download = Job::Download {
        from: path.clone(),
        to: back.clone(),
        root: false,
    };
    run(files, download).await;
    content(&back)
}

/// Replaces `old` with `new`, checks the version of it and restores that.
async fn replace_and_restore(
    files: &Arc<dyn RemoteFs>,
    target: &RemotePath,
    local: &TempFolder,
    (old, new, direct): (&[u8], &[u8], bool),
) {
    run(files, Sandbox::upload(&local.file("old", old), target)).await;
    let keep = keep(local);
    let job = Job::Upload {
        from: local.file("new", new),
        to: target.clone(),
        writing: if direct {
            Writing::Direct
        } else {
            Writing::Beside
        },
        replace: Replace::Any,
        keep: Some(keep.clone()),
    };
    run(files, job).await;

    assert_eq!(there(files, target, local).await, new);
    let kept = versions(&keep, target);
    let [version] = kept.as_slice() else {
        panic!("one version, not {kept:?}");
    };
    assert_eq!(content(version), old);
    run(files, Sandbox::upload(version, target)).await;
    assert_eq!(there(files, target, local).await, old, "restored");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_interrupted_upload_keeps_the_true_old_file() {
    let old = pattern(MEGABYTE + 7);
    let new = pattern(32 * MEGABYTE);
    for direct in [false, true] {
        // Cuts one connection while the new file is under way.
        let proxy = Proxy::cutting_after(20 * MEGABYTE).await;
        let server = Sandbox::new(proxy.port).await;
        let target = server.folder.join("big.bin").expect("name");

        let case = (old.as_slice(), new.as_slice(), direct);
        replace_and_restore(&server.files, &target, &server.local, case).await;

        assert!(proxy.has_cut(), "the test did not interrupt anything");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn every_ftp_server_hands_over_the_old_file_before_it_is_replaced() {
    let old = pattern(MEGABYTE);
    for server in ALL.into_iter().chain([PUREFTPD]) {
        let account = Account::new(server).await;
        let target = account.path("page.html");

        for direct in [false, true] {
            let new = format!("new, direct: {direct}");
            let case = (old.as_slice(), new.as_bytes(), direct);
            // A version of its own for every round.
            let local = TempFolder::new();
            replace_and_restore(&account.files, &target, &local, case).await;
        }
    }
}

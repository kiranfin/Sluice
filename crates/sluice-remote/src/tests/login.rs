//! Transfers whose login is gone although only the user can make the next one.

use std::{path::Path, sync::Arc, time::Duration};

use sluice_core::PARALLEL_TRANSFERS;

use super::{
    Control, Job, Memory, MemoryDialer, Receipt, RemoteError, RemoteFs as _, TempFolder,
    asked_files, path, pattern, upload,
};
use crate::{Pending, Phase, files::Files};

/// Larger than the part that is written again when resuming.
const LARGE: usize = 20 * 1024 * 1024;

fn queued(
    files: &Files<MemoryDialer>,
    source: &Path,
    to: &str,
) -> (Arc<Control>, Pending<Receipt>) {
    let control = Arc::new(Control::patient());
    let job: Job = upload(source, to);
    let work = files.transfer(job, Arc::clone(&control));
    (control, work)
}

async fn until_waiting(controls: &[&Arc<Control>]) {
    let waiting = |control: &&Arc<Control>| control.phase() == Phase::AwaitingLogin;
    let all = async {
        while !controls.iter().all(waiting) {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    let done = tokio::time::timeout(Duration::from_secs(60), all).await;
    done.expect("they wait for a login");
}

/// A large upload that the server cuts off shortly before its end.
fn cut_off(server: &Memory, folder: &TempFolder) -> std::path::PathBuf {
    server.state().cut_after = Some(LARGE - 1024 * 1024);
    folder.file("big.bin", &pattern(LARGE))
}

#[tokio::test]
async fn a_transfer_waits_for_a_new_login_and_resumes() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = cut_off(&server, &folder);
    let old = asked_files(&server, "deploy");
    let (control, work) = queued(&old, &source, "/big.bin");
    until_waiting(&[&control]).await;
    assert_eq!(server.paths().len(), 2, "the unfinished copy stays");

    old.adopt(&asked_files(&server, "deploy"));
    work.await.unwrap();

    assert_eq!(server.data("/big.bin").unwrap(), pattern(LARGE));
    assert!(
        server.state().moved < 2 * LARGE - 4 * 1024 * 1024,
        "resumed"
    );
    assert_eq!(server.paths(), ["/", "/big.bin"], "no temporary file");
}

#[tokio::test]
async fn all_of_them_wait_and_not_only_those_that_had_a_turn() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"made up");
    let old = asked_files(&server, "deploy");
    server.state().drop_connections();
    let queue: Vec<_> = (0..PARALLEL_TRANSFERS + 2)
        .map(|index| queued(&old, &source, &format!("/{index}")))
        .collect();
    let controls: Vec<_> = queue.iter().map(|(control, _)| control).collect();
    until_waiting(&controls).await;

    old.adopt(&asked_files(&server, "deploy"));
    for (_, work) in queue {
        work.await.unwrap();
    }

    assert_eq!(server.paths().len(), PARALLEL_TRANSFERS + 3);
}

#[tokio::test]
async fn waiting_for_a_login_can_be_cancelled() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"made up");
    let old = asked_files(&server, "deploy");
    server.state().drop_connections();
    let (control, work) = queued(&old, &source, "/a");
    until_waiting(&[&control]).await;

    control.cancel();

    assert!(matches!(work.await, Err(RemoteError::Cancelled)));
}

#[tokio::test]
async fn a_login_to_another_account_ends_the_waiting() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"made up");
    let old = asked_files(&server, "deploy");
    server.state().drop_connections();
    let (control, work) = queued(&old, &source, "/a");
    until_waiting(&[&control]).await;

    old.adopt(&asked_files(&server, "root"));

    assert!(matches!(work.await, Err(RemoteError::ServerChanged)));
    assert_eq!(server.data("/a"), None);
}

#[tokio::test]
async fn another_account_leaves_a_login_alone_that_still_works() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"made up");
    let old = asked_files(&server, "deploy");

    old.adopt(&asked_files(&server, "root"));

    let (_, work) = queued(&old, &source, "/a");
    work.await.unwrap();
    assert!(!old.login_is_lost());
}

#[tokio::test(start_paused = true)]
async fn a_transfer_outside_the_queue_ends_with_the_login() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"made up");
    let old = asked_files(&server, "deploy");
    server.state().drop_connections();

    let work = old.transfer(upload(&source, "/a"), Arc::new(Control::default()));

    assert!(matches!(work.await, Err(RemoteError::Disconnected)));
    assert!(old.login_is_lost());
    assert_eq!(server.data(path("/a").as_str()), None);
}

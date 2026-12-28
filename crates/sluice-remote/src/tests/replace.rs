//! Replacing a file without opening it to others or losing it.

use std::{fs, sync::Arc};

use crate::Writing;
use sluice_core::Stamp;

use super::{
    Control, DirectWrite, Job, Memory, RemoteError, RemoteFs as _, Replace, TempFolder, download,
    files, path, pattern, run, upload,
};

/// A server with one private file, and a new version of it on this PC.
fn private_file(mode: u32) -> (Memory, TempFolder, std::path::PathBuf) {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/a", b"old");
    server.rights("/a", mode, None);
    let source = folder.file("a", b"new content");
    (server, folder, source)
}

/// An upload to `/a` that may only replace what is there now.
fn replacing(server: &Memory, source: &std::path::Path) -> Job {
    let item = server.state().items["/a"].clone();
    Job::Upload {
        from: source.to_owned(),
        to: path("/a"),
        writing: Writing::Beside,
        replace: Replace::Only(Stamp {
            size: item.data.len() as u64,
            modified: item.node.modified,
        }),
        keep: None,
    }
}

#[tokio::test]
async fn a_private_file_is_never_copied_into_a_readable_one() {
    let (server, _folder, source) = private_file(0o600);

    run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(server.state().written_under, [Some(0o600)]);
    assert_eq!(server.state().items["/a"].node.permissions, Some(0o600));
}

#[tokio::test]
async fn a_read_only_file_is_replaced_and_stays_read_only() {
    let (server, _folder, source) = private_file(0o444);

    run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(server.data("/a").unwrap(), b"new content");
    assert_eq!(server.state().items["/a"].node.permissions, Some(0o444));
}

#[tokio::test]
async fn a_server_that_keeps_the_rights_wider_asks_before_anything_is_sent() {
    let (server, _folder, source) = private_file(0o600);
    server.state().refuses_attributes = true;

    let result = run(&server, upload(&source, "/a")).await;

    assert!(
        matches!(
            result,
            Err(RemoteError::NeedsDirectWrite(DirectWrite::Permissions))
        ),
        "{result:?}"
    );
    assert_eq!(server.state().moved, 0);
    assert_eq!(server.data("/a").unwrap(), b"old");
    assert_eq!(server.paths(), ["/", "/a"]);
}

#[tokio::test]
async fn rights_that_cannot_be_checked_are_not_risked() {
    let (server, _folder, source) = private_file(0o644);
    server.state().refuses_attributes = true;
    server.state().new_mode = None;

    let result = run(&server, upload(&source, "/a")).await;

    assert!(result.is_err(), "{result:?}");
    assert_eq!(server.data("/a").unwrap(), b"old");
}

#[tokio::test]
async fn a_refusal_that_widens_nothing_does_not_stop_the_upload() {
    let (server, _folder, source) = private_file(0o664);
    server.state().refuses_attributes = true;

    run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(server.data("/a").unwrap(), b"new content");
}

#[tokio::test]
async fn a_file_of_another_owner_keeps_its_owner() {
    let (server, _folder, source) = private_file(0o640);
    server.rights("/a", 0o640, Some((33, 33)));

    run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(server.state().items["/a"].node.owner, Some((33, 33)));
}

#[tokio::test(start_paused = true)]
async fn an_upload_that_arrived_before_the_connection_dropped_is_done() {
    for (atomic, renames) in [(true, 1), (false, 2)] {
        let (server, _folder, source) = private_file(0o644);
        server.state().can_replace = atomic;
        server.state().drop_after_renames = Some(renames);

        let result = run(&server, replacing(&server, &source)).await;

        assert!(result.is_ok(), "atomic {atomic}: {result:?}");
        assert_eq!(server.data("/a").unwrap(), b"new content");
        assert_eq!(server.paths(), ["/", "/a"], "atomic {atomic}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_connection_lost_between_the_two_renames_does_not_lose_the_file() {
    let (server, _folder, source) = private_file(0o644);
    server.state().can_replace = false;
    server.state().drop_after_renames = Some(1);

    let result = run(&server, replacing(&server, &source)).await;

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(server.data("/a").unwrap(), b"new content");
    assert_eq!(server.paths(), ["/", "/a"]);
}

#[tokio::test(start_paused = true)]
async fn the_old_file_goes_back_when_the_server_returns_only_for_tidying_up() {
    let (server, _folder, source) = private_file(0o644);
    server.state().can_replace = false;
    server.state().drop_after_renames = Some(1);
    server.state().away_after_drop = 5;

    let result = run(&server, replacing(&server, &source)).await;

    assert!(
        matches!(result, Err(RemoteError::Unreachable(_))),
        "{result:?}"
    );
    assert_eq!(server.data("/a").unwrap(), b"old");
    assert_eq!(server.paths(), ["/", "/a"]);
}

#[tokio::test(start_paused = true)]
async fn a_server_that_stays_away_leaves_a_name_to_look_for() {
    let (server, _folder, source) = private_file(0o644);
    server.state().can_replace = false;
    server.state().drop_after_renames = Some(1);
    server.state().away_after_drop = usize::MAX;

    let result = run(&server, replacing(&server, &source)).await;

    let paths = server.paths();
    let aside = paths
        .iter()
        .find(|path| path.rsplit_once('.').is_some_and(|(_, end)| end == "old"))
        .unwrap();
    assert_eq!(server.data(aside).unwrap(), b"old");
    let told = result.unwrap_err().to_string();
    assert!(told.contains(aside.as_str()), "{told}");
}

#[tokio::test(start_paused = true)]
async fn a_download_that_loses_the_server_leaves_nothing_on_this_pc() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/big.bin", &pattern(4 * 1024 * 1024));
    let target = folder.file("big.bin", b"old");
    server.state().cut_after = Some(1024 * 1024);
    server.state().away_after_drop = usize::MAX;

    let result = files(&server)
        .transfer(download("/big.bin", &target), Arc::new(Control::default()))
        .await;

    assert!(result.is_err(), "{result:?}");
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(folder.names(), ["big.bin"]);
}

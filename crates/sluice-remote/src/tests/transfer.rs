//! Single files, also when things go wrong.

use std::{fs, sync::Arc};

use super::{
    Control, DirectWrite, Job, Memory, RemoteError, RemoteFs as _, Replace, TempFolder, download,
    files, path, pattern, run, upload,
};
use crate::Writing;

/// Larger than the part that is written again when resuming.
const LARGE: usize = 20 * 1024 * 1024;

#[tokio::test]
async fn an_upload_replaces_the_file_and_keeps_its_permissions() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/index.html", b"old");
    server
        .state()
        .items
        .get_mut("/index.html")
        .unwrap()
        .node
        .permissions = Some(0o640);
    let source = folder.file("index.html", b"new content");

    let receipt = run(&server, upload(&source, "/index.html")).await.unwrap();

    assert_eq!(server.data("/index.html").unwrap(), b"new content");
    assert_eq!(server.paths(), ["/", "/index.html"], "no temporary file");
    let item = server.state().items["/index.html"].clone();
    assert_eq!(item.node.permissions, Some(0o640));
    assert_eq!(item.node.modified, receipt.local.modified);
    assert_eq!(receipt.local, receipt.server);
}

#[tokio::test(start_paused = true)]
async fn a_lost_connection_is_resumed_and_not_started_over() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let content = pattern(LARGE);
    let source = folder.file("big.bin", &content);
    server.state().cut_after = Some(LARGE - 1024 * 1024);

    run(&server, upload(&source, "/big.bin")).await.unwrap();

    assert_eq!(server.data("/big.bin").unwrap(), content);
    assert!(server.state().moved < 2 * LARGE - 4 * 1024 * 1024);
    assert_eq!(server.paths(), ["/", "/big.bin"]);
}

#[tokio::test(start_paused = true)]
async fn an_upload_starts_over_where_the_server_continues_none() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let content = pattern(LARGE);
    let source = folder.file("big.bin", &content);
    server.state().cut_after = Some(LARGE - 1024 * 1024);
    server.state().continues_uploads = false;

    run(&server, upload(&source, "/big.bin")).await.unwrap();

    assert_eq!(server.data("/big.bin").unwrap(), content);
    assert_eq!(server.paths(), ["/", "/big.bin"]);
}

#[tokio::test(start_paused = true)]
async fn an_unreachable_server_is_given_up_after_a_few_attempts() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"x");
    server.state().unreachable = true;

    let result = run(&server, upload(&source, "/a")).await;

    assert!(matches!(result, Err(RemoteError::Unreachable(_))));
    assert_eq!(server.state().dials, 6, "one attempt and five retries");
}

#[tokio::test]
async fn cancelling_leaves_the_old_file_and_nothing_else() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/big.bin", b"old");
    let source = folder.file("big.bin", &pattern(LARGE));
    let control = Arc::new(Control::default());
    server.state().cancel_after = Some((1024 * 1024, Arc::clone(&control)));

    let result = files(&server)
        .transfer(upload(&source, "/big.bin"), control)
        .await;

    assert!(matches!(result, Err(RemoteError::Cancelled)));
    assert_eq!(server.data("/big.bin").unwrap(), b"old");
    assert_eq!(server.paths(), ["/", "/big.bin"]);
}

#[tokio::test]
async fn a_folder_without_room_for_a_temporary_file_asks_before_writing_directly() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/app.conf", b"old");
    server.state().closed.insert("/".into());
    let source = folder.file("app.conf", b"new");

    let refused = run(&server, upload(&source, "/app.conf")).await;
    assert!(matches!(
        refused,
        Err(RemoteError::NeedsDirectWrite(DirectWrite::ClosedFolder))
    ));
    assert_eq!(server.data("/app.conf").unwrap(), b"old");

    let direct = Job::Upload {
        from: source,
        to: path("/app.conf"),
        writing: Writing::Direct,
        replace: Replace::Any,
        keep: None,
    };
    run(&server, direct).await.unwrap();
    assert_eq!(server.data("/app.conf").unwrap(), b"new");
}

#[tokio::test]
async fn a_closed_file_in_a_closed_folder_is_not_offered_to_be_written_directly() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/app.conf", b"old");
    server.rights("/app.conf", 0o444, None);
    server.state().closed.insert("/".into());
    let source = folder.file("app.conf", b"new");

    let refused = run(&server, upload(&source, "/app.conf")).await;

    assert!(matches!(refused, Err(RemoteError::PermissionDenied)));
    assert_eq!(server.data("/app.conf").unwrap(), b"old");
}

#[tokio::test]
async fn a_server_without_atomic_rename_still_ends_with_one_file() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/a", b"old");
    server.state().can_replace = false;
    let source = folder.file("a", b"new");

    run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(server.data("/a").unwrap(), b"new");
    assert_eq!(server.paths(), ["/", "/a"]);
}

#[tokio::test]
async fn a_link_stays_a_link_and_its_target_is_written() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.folder("/releases");
    server.file("/releases/current.conf", b"old");
    server.link("/app.conf", "/releases/current.conf");
    let source = folder.file("app.conf", b"new");

    run(&server, upload(&source, "/app.conf")).await.unwrap();

    assert_eq!(server.data("/releases/current.conf").unwrap(), b"new");
    assert!(server.state().items["/app.conf"].points_to.is_some());
}

#[tokio::test]
async fn the_server_time_is_reported_where_it_cannot_be_set() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.state().keeps_times = false;
    let source = folder.file("a", b"x");

    let receipt = run(&server, upload(&source, "/a")).await.unwrap();

    assert_eq!(receipt.server.modified, Some(1_000));
    assert_ne!(receipt.local, receipt.server);
}

#[tokio::test(start_paused = true)]
async fn a_download_resumes_and_keeps_the_time() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let content = pattern(LARGE);
    server.file("/big.bin", &content);
    server.state().cut_after = Some(LARGE - 1024 * 1024);
    let target = folder.file("big.bin", b"old");

    let receipt = run(&server, download("/big.bin", &target)).await.unwrap();

    assert_eq!(fs::read(&target).unwrap(), content);
    assert_eq!(folder.names(), ["big.bin"]);
    assert!(server.state().moved < 2 * LARGE - 4 * 1024 * 1024);
    let modified = fs::metadata(&target).unwrap().modified().unwrap();
    let seconds = modified.duration_since(std::time::UNIX_EPOCH).unwrap();
    assert_eq!(
        i64::try_from(seconds.as_secs()).ok(),
        receipt.server.modified
    );
}

#[tokio::test]
async fn a_cancelled_download_leaves_the_old_file() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/big.bin", &pattern(LARGE));
    let target = folder.file("big.bin", b"old");
    let control = Arc::new(Control::default());
    server.state().cancel_after = Some((1024 * 1024, Arc::clone(&control)));

    let result = files(&server)
        .transfer(download("/big.bin", &target), control)
        .await;

    assert!(matches!(result, Err(RemoteError::Cancelled)));
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(folder.names(), ["big.bin"]);
}

/// Holds `path` as a program does that shares it with nobody.
#[cfg(windows)]
fn held(path: &std::path::Path) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt as _;
    fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(path)
        .unwrap()
}

/// Whether Windows refused because another program has the file.
#[cfg(windows)]
fn in_use(result: &Result<crate::Receipt, RemoteError>) -> bool {
    matches!(result, Err(RemoteError::Local(error)) if error.raw_os_error() == Some(32))
}

#[cfg(windows)]
#[tokio::test(start_paused = true)]
async fn a_file_that_another_program_holds_keeps_its_content() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/a.txt", b"from the server");
    let target = folder.file("a.txt", b"old");
    let holder = held(&target);

    let result = run(&server, download("/a.txt", &target)).await;
    drop(holder);

    assert!(in_use(&result), "{result:?}");
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(folder.names(), ["a.txt"], "no temporary file stays");
}

#[cfg(windows)]
#[tokio::test(start_paused = true)]
async fn a_held_file_is_not_uploaded_as_something_else() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/a.txt", b"old");
    let source = folder.file("a.txt", b"new");
    let holder = held(&source);

    let result = run(&server, upload(&source, "/a.txt")).await;
    drop(holder);

    assert!(in_use(&result), "{result:?}");
    assert_eq!(server.data("/a.txt").unwrap(), b"old");
    assert_eq!(server.paths(), ["/", "/a.txt"]);
}

/// An upload of `source` to `/a` that may only replace `replace`.
fn guarded(source: &std::path::Path, replace: Replace) -> Job {
    Job::Upload {
        from: source.to_owned(),
        to: path("/a"),
        writing: Writing::Beside,
        replace,
        keep: None,
    }
}

#[tokio::test]
async fn a_file_that_changed_meanwhile_is_not_replaced() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"mine");
    let first = run(&server, guarded(&source, Replace::Nothing))
        .await
        .unwrap();
    server.file("/a", b"theirs, changed");

    let result = run(&server, guarded(&source, Replace::Only(first.server))).await;

    let Err(RemoteError::Changed(Some(found))) = result else {
        panic!("{result:?}");
    };
    assert_eq!(server.data("/a").unwrap(), b"theirs, changed");
    assert_eq!(server.paths(), ["/", "/a"], "no temporary file");
    // With what was found, it may be replaced after all.
    run(&server, guarded(&source, Replace::Only(found)))
        .await
        .unwrap();
    assert_eq!(server.data("/a").unwrap(), b"mine");
}

#[tokio::test]
async fn a_name_that_has_to_be_free_is_not_taken_over() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"mine");
    server.file("/a", b"theirs");

    let result = run(&server, guarded(&source, Replace::Nothing)).await;

    assert!(matches!(result, Err(RemoteError::Changed(Some(_)))));
    assert_eq!(server.data("/a").unwrap(), b"theirs");
}

#[test]
fn only_the_temporary_names_of_sluice_count_as_temporary() {
    assert!(crate::is_temporary(&crate::transfer::part_name()));
    assert!(crate::is_temporary(".sluice-abc.old"));
    assert!(!crate::is_temporary("video.part"));
    assert!(!crate::is_temporary(".sluice-notes.txt"));
}

#[tokio::test]
async fn transfers_wait_where_the_server_allows_fewer_sessions() {
    let server = Memory::new();
    // The two refusals arrive while the one session is still being opened.
    server.state().sessions = Some(1);
    let folder = TempFolder::new();
    let files = files(&server);
    let send = |name: &str| {
        let source = folder.file(name, &pattern(1000));
        let job = upload(&source, &format!("/{name}"));
        files.transfer(job, Arc::new(Control::default()))
    };

    let (a, b, c) = tokio::join!(send("a"), send("b"), send("c"));

    assert!(a.is_ok() && b.is_ok() && c.is_ok(), "{a:?} {b:?} {c:?}");
}

#[tokio::test]
async fn a_server_without_room_for_a_single_transfer_says_why() {
    let server = Memory::new();
    server.state().sessions = Some(0);
    let folder = TempFolder::new();
    let source = folder.file("a", b"a");

    let result = run(&server, upload(&source, "/a")).await;

    assert!(matches!(result, Err(RemoteError::NoChannel)));
}

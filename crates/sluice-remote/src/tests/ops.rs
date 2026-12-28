//! Folders and names on the server.

use super::{Memory, RemoteError, RemoteFs as _, files, path};

#[tokio::test]
async fn deleting_a_folder_removes_links_and_never_what_they_point_to() {
    let server = Memory::new();
    server.folder("/shared");
    server.file("/shared/keep.txt", b"keep");
    server.folder("/site");
    server.folder("/site/assets");
    server.file("/site/assets/a.css", b"a");
    server.link("/site/shared", "/shared");

    files(&server).delete(path("/site")).await.unwrap();

    assert_eq!(server.paths(), ["/", "/shared", "/shared/keep.txt"]);
}

#[tokio::test]
async fn deleting_a_link_to_a_folder_only_removes_the_link() {
    let server = Memory::new();
    server.folder("/shared");
    server.file("/shared/keep.txt", b"keep");
    server.link("/way", "/shared");

    files(&server).delete(path("/way")).await.unwrap();

    assert_eq!(server.paths(), ["/", "/shared", "/shared/keep.txt"]);
}

#[tokio::test]
async fn a_new_folder_brings_its_parents() {
    let server = Memory::new();
    let account = files(&server);

    account.make_folder(path("/a/b/c")).await.unwrap();
    account.make_folder(path("/a/b")).await.unwrap();

    assert_eq!(server.paths(), ["/", "/a", "/a/b", "/a/b/c"]);
}

#[tokio::test]
async fn renaming_never_replaces_anything() {
    let server = Memory::new();
    server.file("/a", b"a");
    server.file("/b", b"b");
    let account = files(&server);

    let result = account.rename(path("/a"), path("/b")).await;

    assert!(matches!(result, Err(RemoteError::AlreadyExists)));
    account.rename(path("/a"), path("/c")).await.unwrap();
    assert_eq!(server.paths(), ["/", "/b", "/c"]);
}

#[tokio::test]
async fn a_link_that_looks_like_a_folder_is_removed_and_never_entered() {
    let server = Memory::new();
    server.folder("/shared");
    server.file("/shared/keep.txt", b"keep");
    server.folder("/site");
    server.link("/site/shared", "/shared");
    server.state().hides_links = true;

    files(&server).delete(path("/site")).await.unwrap();

    assert_eq!(server.paths(), ["/", "/shared", "/shared/keep.txt"]);
}

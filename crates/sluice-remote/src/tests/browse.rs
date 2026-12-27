//! The connection for browsing after it is gone.

use super::{Memory, RemoteError, RemoteFs as _, asked_files, files, path};

/// A server with one folder.
fn server() -> Memory {
    let server = Memory::new();
    server.folder("/srv");
    server
}

#[tokio::test]
async fn browsing_goes_on_with_a_new_connection() {
    let server = server();
    let files = files(&server);
    server.state().drop_connections();

    files.list(path("/srv")).await.unwrap();
    files.make_folder(path("/srv/new")).await.unwrap();

    assert_eq!(server.state().dials, 1, "one new connection for both");
}

#[tokio::test]
async fn a_server_that_cannot_be_reached_is_tried_again_the_next_time() {
    let server = server();
    let files = files(&server);
    server.state().drop_connections();
    server.state().unreachable = true;

    let away = files.list(path("/srv")).await;
    assert!(matches!(away, Err(RemoteError::Unreachable(_))));

    server.state().unreachable = false;
    files.list(path("/srv")).await.unwrap();
}

#[tokio::test]
async fn a_login_that_only_the_user_can_renew_stays_lost_until_then() {
    let server = server();
    let old = asked_files(&server, "deploy");
    server.state().drop_connections();

    let lost = old.list(path("/srv")).await;
    assert!(matches!(lost, Err(RemoteError::Disconnected)));
    assert_eq!(server.state().dials, 0, "no login of its own");

    old.adopt(&asked_files(&server, "deploy"));
    old.list(path("/srv")).await.unwrap();
}

#[tokio::test]
async fn the_password_for_sudo_does_not_outlive_the_connection() {
    let server = server();
    let files = files(&server);
    assert!(files.root_password(Some("word".to_owned().into())));
    server.state().drop_connections();
    server.state().unreachable = true;

    files.list(path("/srv")).await.unwrap_err();

    assert!(!files.knows_root_password());
}

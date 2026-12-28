use std::sync::Arc;

use sluice_core::ModeChange;

use super::{Memory, files, path};
use crate::{Inside, Miss, ModeJob, ModeReport, ModeRun, RemoteError, RemoteFs};

fn octal(text: &str) -> ModeChange {
    ModeChange::from_octal(text).unwrap()
}

/// A change of entries in `/site`, with 755 and 644 for what is inside.
fn job(names: &[&str], picked: ModeChange, inside: bool) -> ModeJob {
    ModeJob {
        folder: path("/site"),
        names: names.iter().map(|&name| name.to_owned()).collect(),
        picked,
        inside: inside.then(|| Inside {
            folders: octal("755"),
            files: octal("644"),
        }),
    }
}

fn site() -> Memory {
    let server = Memory::new();
    server.folder("/site");
    server.folder("/site/assets");
    server.file("/site/assets/logo.png", b"logo");
    server.file("/site/index.html", b"page");
    server.file("/secret.key", b"key");
    server.link("/site/assets/key", "/secret.key");
    for folder in ["/site", "/site/assets"] {
        server.rights(folder, 0o700, None);
    }
    server
}

async fn change(server: &Memory, job: ModeJob) -> Result<ModeReport, RemoteError> {
    files(server)
        .set_permissions(job, Arc::new(ModeRun::default()))
        .await
}

fn mode(server: &Memory, path: &str) -> u32 {
    server.state().items[path].node.permissions.unwrap()
}

#[tokio::test]
async fn only_what_was_ticked_changes_on_each_entry() {
    let server = site();
    server.rights("/site/index.html", 0o600, None);
    let mut change_group = ModeChange::default();
    change_group.switch(0o040, true);

    let report = change(&server, job(&["assets", "index.html"], change_group, false))
        .await
        .unwrap();

    assert_eq!(report.changed, 2);
    assert_eq!(mode(&server, "/site/assets"), 0o740);
    assert_eq!(mode(&server, "/site/index.html"), 0o640);
    assert_eq!(mode(&server, "/site/assets/logo.png"), 0o644);
}

#[tokio::test]
async fn content_is_changed_and_links_are_left_out() {
    let server = site();
    server.link("/site/shortcut", "/secret.key");

    let report = change(&server, job(&["assets", "shortcut"], octal("750"), true))
        .await
        .unwrap();

    assert_eq!((report.changed, report.links), (2, 2));
    assert_eq!(mode(&server, "/site/assets"), 0o750);
    assert_eq!(mode(&server, "/site/assets/logo.png"), 0o644);
    assert_eq!(mode(&server, "/secret.key"), 0o644);
}

#[tokio::test]
async fn a_linked_folder_the_server_hides_is_not_entered() {
    let server = site();
    server.folder("/keep");
    server.file("/keep/file", b"kept");
    server.rights("/keep/file", 0o600, None);
    server.link("/site/assets/way", "/keep");
    server.state().hides_links = true;

    change(&server, job(&["assets"], octal("755"), true))
        .await
        .unwrap();

    assert_eq!(mode(&server, "/keep/file"), 0o600);
}

#[tokio::test]
async fn a_folder_that_gains_access_comes_first_and_one_that_loses_it_last() {
    let server = site();
    let order = |server: &Memory| std::mem::take(&mut server.state().chmodded);

    change(&server, job(&["assets"], octal("755"), true))
        .await
        .unwrap();
    assert_eq!(order(&server), ["/site/assets"]);

    server.rights("/site/assets/logo.png", 0o600, None);
    change(&server, job(&["assets"], octal("600"), true))
        .await
        .unwrap();
    assert_eq!(order(&server), ["/site/assets/logo.png", "/site/assets"]);
}

#[tokio::test]
async fn what_fails_is_listed_and_the_rest_goes_on() {
    let server = site();
    server.file("/site/assets/old.css", b"css");
    server.rights("/site/assets/old.css", 0o600, None);
    server.rights("/site/assets/logo.png", 0o600, None);
    server
        .state()
        .foreign
        .insert("/site/assets/logo.png".into());

    let report = change(&server, job(&["assets", "gone"], octal("755"), true))
        .await
        .unwrap();

    let missed: Vec<&str> = report.missed.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(missed, ["assets/logo.png", "gone"]);
    assert_eq!(mode(&server, "/site/assets/old.css"), 0o644);
}

#[tokio::test]
async fn rights_the_server_keeps_differently_are_told() {
    let server = site();
    server.state().drops_bits = 0o2000;

    let report = change(&server, job(&["assets"], octal("2755"), false))
        .await
        .unwrap();

    assert_eq!(report.changed, 0);
    assert!(matches!(report.missed[0].why, Miss::Kept));
}

#[tokio::test]
async fn a_server_without_the_command_changes_nothing() {
    let server = site();
    server.state().no_chmod = true;

    let report = change(&server, job(&["assets", "index.html"], octal("755"), true)).await;

    assert!(matches!(report, Err(RemoteError::ChmodUnsupported)));
    assert_eq!(mode(&server, "/site/index.html"), 0o644);
}

#[tokio::test]
async fn a_cancelled_change_stops_before_the_next_entry() {
    let server = site();
    let run = Arc::new(ModeRun::default());
    run.cancel();

    let report = files(&server)
        .set_permissions(job(&["assets"], octal("755"), true), run)
        .await
        .unwrap();

    assert!(report.cancelled);
    assert_eq!(server.state().chmodded, Vec::<String>::new());
}

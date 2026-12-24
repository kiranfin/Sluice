//! What comparing two whole folders finds.

use sluice_core::{EntryKind, Stamp, State};

use super::{Memory, TempFolder, files, keep_time, path, rules};
use crate::{Comparison, RemoteError, Scan, Skip, compare_tree};

/// A file of this PC with the time of the files in memory.
fn here(folder: &TempFolder, name: &str, data: &[u8]) {
    keep_time(&folder.file(name, data));
}

async fn compare(server: &Memory, folder: &TempFolder) -> Comparison {
    let account = files(server);
    compare_tree(
        &account,
        folder.0.clone(),
        path("/www"),
        &rules(),
        &Scan::default(),
    )
    .await
    .unwrap()
}

fn states(found: &Comparison) -> Vec<(&str, State)> {
    found
        .differences
        .iter()
        .map(|difference| (difference.path.as_str(), difference.state))
        .collect()
}

fn left_out(found: &Comparison) -> Vec<(&str, Skip)> {
    found
        .left_out
        .iter()
        .map(|(name, why)| (name.as_str(), *why))
        .collect()
}

/// `www/css/parts` on both sides.
fn website() -> (Memory, TempFolder) {
    let (server, folder) = (Memory::new(), TempFolder::new());
    std::fs::create_dir_all(folder.0.join("css/parts")).unwrap();
    server.folder("/www");
    server.folder("/www/css");
    server.folder("/www/css/parts");
    (server, folder)
}

#[tokio::test]
async fn differences_are_found_all_the_way_down() {
    let (server, folder) = website();
    here(&folder, "css/parts/same.css", b"same");
    server.file("/www/css/parts/same.css", b"same");
    here(&folder, "css/parts/changed.css", b"longer");
    server.file("/www/css/parts/changed.css", b"old");
    here(&folder, "css/parts/newer.css", b"mine");
    server.file("/www/css/parts/newer.css", b"mine");
    server
        .state()
        .items
        .get_mut("/www/css/parts/newer.css")
        .unwrap()
        .node
        .modified = Some(4_000_000_000);
    here(&folder, "css/new.css", b"new");
    here(&folder, "img/icons/a.svg", b"a");
    server.file("/www/css/old.css", b"old");
    server.folder("/www/uploads");
    server.file("/www/uploads/photo.jpg", b"x");

    let found = compare(&server, &folder).await;

    assert_eq!(
        states(&found),
        [
            ("css/new.css", State::New),
            ("css/old.css", State::ServerOnly),
            ("css/parts/changed.css", State::Changed),
            ("css/parts/newer.css", State::ServerNewer),
            ("img/icons/a.svg", State::New),
            ("uploads", State::ServerOnly),
        ]
    );
    let uploads = &found.differences[5];
    assert_eq!((uploads.kind, uploads.local), (EntryKind::Folder, None));
    assert_eq!(uploads.contains, Some(1));
    let changed = &found.differences[2];
    let sizes = |stamp: Option<Stamp>| stamp.map(|stamp| stamp.size);
    assert_eq!(
        (sizes(changed.local), sizes(changed.server)),
        (Some(6), Some(3))
    );
    assert_eq!(left_out(&found), []);
}

#[tokio::test]
async fn a_folder_only_the_server_has_says_how_much_is_in_it() {
    let (server, folder) = website();
    server.folder("/www/old");
    server.folder("/www/old/deeper");
    server.file("/www/old/a", b"a");
    server.file("/www/old/.env", b"ignored, but it would be deleted too");
    server.file("/www/old/deeper/b", b"b");
    server.link("/www/old/deeper/way", "/www");
    server.folder("/www/shut");
    server.folder("/www/shut/closed");
    server.state().locked.insert("/www/shut/closed".into());

    let found = compare(&server, &folder).await;

    let contains: Vec<_> = found
        .differences
        .iter()
        .map(|difference| (difference.path.as_str(), difference.contains))
        .collect();
    assert_eq!(contains, [("old", Some(4)), ("shut", None)]);
    assert_eq!(left_out(&found), []);
}

#[tokio::test]
async fn a_new_folder_with_nothing_in_it_is_a_line_of_its_own() {
    let (server, folder) = website();
    std::fs::create_dir_all(folder.0.join("cache/deeper")).unwrap();
    here(&folder, "logs/.env", b"ignored");

    let found = compare(&server, &folder).await;

    assert_eq!(
        states(&found),
        [("cache/deeper", State::New), ("logs", State::New)]
    );
    assert_eq!(found.differences[1].kind, EntryKind::Folder);
}

#[tokio::test]
async fn ignored_names_are_left_alone_on_both_sides() {
    let (server, folder) = website();
    here(&folder, ".env", b"secret");
    here(&folder, "node_modules/a.js", b"a");
    server.folder("/www/.git");
    server.file("/www/css/.env.production", b"secret");

    let found = compare(&server, &folder).await;

    assert_eq!(found, Comparison::default());
}

#[tokio::test]
async fn links_clashes_and_unsafe_names_are_listed_and_not_touched() {
    let (server, folder) = website();
    server.file("/www/CON", b"x");
    server.file("/www/thing", b"x");
    here(&folder, "thing/inside", b"x");
    server.link("/www/loop", "/www");
    server.link("/www/linked", "/www/css");
    here(&folder, "linked/a", b"a");

    let found = compare(&server, &folder).await;

    assert_eq!(states(&found), []);
    assert_eq!(
        left_out(&found),
        [
            ("CON", Skip::UnsafeName),
            ("linked", Skip::LinkedFolder),
            ("loop", Skip::LinkedFolder),
            ("thing", Skip::Clash),
        ]
    );
}

#[tokio::test]
async fn a_server_that_hides_links_is_asked_about_every_folder() {
    let (server, folder) = website();
    server.link("/www/loop", "/www");
    server.link("/www/css/again", "/www");
    here(&folder, "css/again/a", b"a");
    server.state().hides_links = true;

    let found = compare(&server, &folder).await;

    assert_eq!(states(&found), []);
    assert_eq!(
        left_out(&found),
        [
            ("css/again", Skip::LinkedFolder),
            ("loop", Skip::LinkedFolder)
        ]
    );
}

#[cfg(windows)]
#[tokio::test]
async fn a_linked_folder_of_this_pc_is_not_entered() {
    let (server, folder) = website();
    let elsewhere = TempFolder::new();
    elsewhere.file("secret", b"x");
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([folder.0.join("away"), elsewhere.0.clone()])
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");

    let found = compare(&server, &folder).await;

    assert_eq!(left_out(&found), [("away", Skip::LinkedFolder)]);
    assert!(
        !states(&found)
            .iter()
            .any(|(name, _)| name.starts_with("away"))
    );
}

#[tokio::test]
async fn a_folder_that_cannot_be_read_is_left_out_and_the_rest_compared() {
    let (server, folder) = website();
    here(&folder, "css/a.css", b"a");
    here(&folder, "index.html", b"x");
    server.state().locked.insert("/www/css".into());

    let found = compare(&server, &folder).await;

    assert_eq!(states(&found), [("index.html", State::New)]);
    assert_eq!(left_out(&found), [("css", Skip::Unreadable)]);
}

#[tokio::test]
async fn an_unreadable_folder_to_compare_fails_instead_of_looking_empty() {
    let (server, folder) = website();
    server.file("/www/index.html", b"x");
    let (account, rules, scan) = (files(&server), rules(), Scan::default());
    let missing = folder.0.join("gone");

    let without_local = compare_tree(&account, missing, path("/www"), &rules, &scan).await;
    server.state().locked.insert("/www".into());
    let top = folder.0.clone();
    let without_server = compare_tree(&account, top, path("/www"), &rules, &scan).await;

    assert!(matches!(without_local, Err(RemoteError::Local(_))));
    assert!(matches!(without_server, Err(RemoteError::PermissionDenied)));
}

#[tokio::test]
async fn a_server_folder_that_is_not_there_yet_makes_everything_new() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    here(&folder, "a/b.txt", b"b");

    let found = compare(&server, &folder).await;

    assert_eq!(states(&found), [("a/b.txt", State::New)]);
}

#[tokio::test]
async fn what_the_last_transfer_left_counts_as_equal() {
    let (server, folder) = website();
    here(&folder, "a.txt", b"a");
    server.file("/www/a.txt", b"a");
    server
        .state()
        .items
        .get_mut("/www/a.txt")
        .unwrap()
        .node
        .modified = Some(9_000);
    let stamp = |modified| Stamp {
        size: 1,
        modified: Some(modified),
    };
    let mut rules = rules();
    rules.synced.record(
        &rules.server.clone(),
        &path("/www/a.txt"),
        stamp(1_000),
        stamp(9_000),
    );
    let account = files(&server);

    let found = compare_tree(
        &account,
        folder.0.clone(),
        path("/www"),
        &rules,
        &Scan::default(),
    )
    .await
    .unwrap();

    assert_eq!(found, Comparison::default());
}

#[tokio::test]
async fn more_folders_than_are_asked_at_once_are_all_looked_at() {
    let (server, folder) = website();
    for index in 0..30 {
        server.folder(&format!("/www/{index:02}"));
        here(&folder, &format!("{index:02}/a"), b"a");
    }
    let (account, scan) = (files(&server), Scan::default());

    let found = compare_tree(&account, folder.0.clone(), path("/www"), &rules(), &scan)
        .await
        .unwrap();

    let new = found.differences.iter().filter(|d| d.state == State::New);
    assert_eq!(new.count(), 30);
    // The top folder, `css`, `parts` and the thirty.
    assert_eq!(scan.seen(), (33, 30));
}

#[tokio::test]
async fn a_cancelled_comparison_ends_with_that() {
    let (server, folder) = website();
    let (account, scan) = (files(&server), Scan::default());
    scan.cancel();

    let found = compare_tree(&account, folder.0.clone(), path("/www"), &rules(), &scan).await;

    assert!(matches!(found, Err(RemoteError::Cancelled)));
}

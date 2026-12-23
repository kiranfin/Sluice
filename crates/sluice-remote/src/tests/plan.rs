//! What a selection comes down to.

use std::{fs, path::PathBuf};

use sluice_core::{Entry, IgnoreRules};

use super::{Memory, RemoteFs as _, TempFolder, files, path};
use crate::{Folder, Job, Plan, Skip, plan_download, plan_upload};

fn targets(plan: &Plan) -> Vec<String> {
    plan.files
        .iter()
        .map(|file| match &file.job {
            Job::Upload { to, .. } => to.as_str().to_owned(),
            Job::Download { to, .. } => to.display().to_string(),
        })
        .collect()
}

#[tokio::test]
async fn a_folder_upload_creates_what_is_missing_and_leaves_secrets_behind() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    folder.file("dist/index.html", b"x");
    folder.file("dist/img/logo.svg", b"x");
    folder.file("dist/.env", b"secret");
    folder.file("dist/node_modules/x.js", b"x");

    let plan = plan_upload(
        &files(&server),
        vec![folder.0.join("dist")],
        path("/"),
        &IgnoreRules::default(),
    )
    .await
    .unwrap();

    assert_eq!(targets(&plan), ["/dist/img/logo.svg", "/dist/index.html"]);
    assert_eq!(
        plan.folders,
        [
            Folder::Server(path("/dist")),
            Folder::Server(path("/dist/img"))
        ]
    );
}

#[tokio::test]
async fn a_picked_file_is_uploaded_even_if_folders_would_leave_it() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let secret = folder.file(".env", b"secret");

    let plan = plan_upload(
        &files(&server),
        vec![secret],
        path("/"),
        &IgnoreRules::default(),
    )
    .await
    .unwrap();

    assert_eq!(targets(&plan), ["/.env"]);
}

#[tokio::test]
async fn newer_copies_on_the_server_are_flagged() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.file("/a", b"server");
    let far_future = 4_000_000_000;
    server.state().items.get_mut("/a").unwrap().node.modified = Some(far_future);
    let source = folder.file("a", b"local");

    let plan = plan_upload(
        &files(&server),
        vec![source],
        path("/"),
        &IgnoreRules::default(),
    )
    .await
    .unwrap();

    assert_eq!(plan.newer_targets().collect::<Vec<_>>(), ["a"]);
}

#[tokio::test]
async fn a_missing_target_folder_is_planned_to_be_created() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let source = folder.file("a", b"x");

    let plan = plan_upload(
        &files(&server),
        vec![source],
        path("/new/deeper"),
        &IgnoreRules::default(),
    )
    .await
    .unwrap();

    assert_eq!(plan.folders, [Folder::Server(path("/new/deeper"))]);
}

#[tokio::test]
async fn a_download_refuses_names_that_would_leave_the_folder_or_collide() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    let hostile = [r"..\..\evil.dll", "CON", "a:stream", "trailing."];
    let mut picked: Vec<Entry> = hostile
        .iter()
        .map(|name| Entry::file(name, 1, None))
        .collect();
    picked.push(Entry::file("Readme.md", 1, None));
    picked.push(Entry::file("README.md", 1, None));

    let plan = plan_download(&files(&server), path("/"), picked, folder.0.clone())
        .await
        .unwrap();

    assert_eq!(
        targets(&plan),
        [folder.0.join("Readme.md").display().to_string()]
    );
    let reasons: Vec<Skip> = plan.skipped.iter().map(|(_, why)| *why).collect();
    assert_eq!(
        reasons,
        [
            Skip::UnsafeName,
            Skip::UnsafeName,
            Skip::UnsafeName,
            Skip::UnsafeName,
            Skip::Clash
        ]
    );
}

#[tokio::test]
async fn a_folder_download_keeps_links_to_folders_out() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.folder("/site");
    server.file("/site/a", b"a");
    server.link("/site/loop", "/site");
    let account = files(&server);
    let picked = account.list(path("/")).await.unwrap();

    let plan = plan_download(&account, path("/"), picked, folder.0.clone())
        .await
        .unwrap();

    let site: PathBuf = folder.0.join("site");
    assert_eq!(targets(&plan), [site.join("a").display().to_string()]);
    assert_eq!(plan.folders, [Folder::Local(site)]);
    assert_eq!(plan.skipped, [("loop".to_owned(), Skip::LinkedFolder)]);
    assert!(
        fs::read_dir(&folder.0).unwrap().next().is_none(),
        "planning writes nothing"
    );
}

#[tokio::test]
async fn a_folder_download_does_not_go_round_through_a_link_that_looks_like_a_folder() {
    let (server, folder) = (Memory::new(), TempFolder::new());
    server.folder("/site");
    server.file("/site/a", b"a");
    server.link("/site/loop", "/site");
    server.state().hides_links = true;
    let account = files(&server);
    let picked = account.list(path("/")).await.unwrap();

    let plan = plan_download(&account, path("/"), picked, folder.0.clone())
        .await
        .unwrap();

    assert_eq!(plan.skipped, [("loop".to_owned(), Skip::LinkedFolder)]);
    assert_eq!(plan.files.len(), 1);
}

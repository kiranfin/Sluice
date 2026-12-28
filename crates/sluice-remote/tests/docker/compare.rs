//! Comparing whole folders, on all test servers.
//!
//! Start them with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

use std::{fs, path::Path, sync::Arc};

use sluice_core::{CompareRules, IgnoreRules, RemotePath, ServerId, State, Synced};
use sluice_remote::{
    Comparison, Control, Folder, Job, RemoteError, RemoteFs, Replace, Scan, Skip, Writing,
    compare_tree, plan_upload,
};

use crate::account::{ALL, Account, PUREFTPD};
use crate::support::{Sandbox, TempFolder};
use crate::test_server;

/// One account and a folder `site` to publish into it.
struct Site {
    files: Arc<dyn RemoteFs>,
    local: std::path::PathBuf,
    server: RemotePath,
    rules: CompareRules,
    name: String,
}

impl Site {
    fn new(files: &Arc<dyn RemoteFs>, folder: &RemotePath, local: &TempFolder, name: &str) -> Self {
        let local = local.0.join("site");
        fs::create_dir_all(local.join("css/parts")).expect("folders");
        fs::write(local.join("index.html"), "page").expect("file");
        fs::write(local.join("css/parts/site.css"), "body {}").expect("file");
        fs::write(local.join(".env"), "SECRET=1").expect("file");
        Self {
            files: Arc::clone(files),
            local,
            server: folder.join("site").expect("name"),
            rules: CompareRules {
                server: ServerId(name.to_owned()),
                ignore: IgnoreRules::default(),
                synced: Synced::default(),
            },
            name: name.to_owned(),
        }
    }

    async fn send(&mut self, job: Job) {
        let Job::Upload { to, .. } = &job else {
            panic!("an upload");
        };
        let to = to.clone();
        let done = self.files.transfer(job, Arc::new(Control::default())).await;
        let receipt = done.expect("upload");
        let synced = &mut self.rules.synced;
        synced.record(&self.rules.server, &to, receipt.local, receipt.server);
    }

    /// Uploads the folder as the app does and says how many files went and stayed.
    async fn publish(&mut self) -> (usize, usize) {
        let above = self.server.parent().expect("folder");
        let sources = vec![self.local.clone()];
        let plan = plan_upload(&*self.files, sources, above, &self.rules)
            .await
            .expect("plan");
        for folder in plan.folders {
            if let Folder::Server(path) = folder {
                self.files.make_folder(path).await.expect("folder");
            }
        }
        let counts = (plan.files.len(), plan.unchanged);
        for planned in plan.files {
            self.send(planned.job).await;
        }
        counts
    }

    async fn compare(&self) -> Comparison {
        let (local, server) = (self.local.clone(), self.server.clone());
        compare_tree(&*self.files, local, server, &self.rules, &Scan::default())
            .await
            .expect("comparison")
    }

    fn upload_to(&self, from: &Path, path: &str, replace: Replace) -> Job {
        let to = path
            .split('/')
            .try_fold(self.server.clone(), |folder, name| folder.join(name));
        Job::Upload {
            from: from.to_owned(),
            to: to.expect("name"),
            writing: Writing::Beside,
            replace,
            keep: None,
        }
    }

    /// Publishes, changes a file two folders down and sends exactly what was compared.
    async fn publish_and_change(&mut self) {
        let name = self.name.clone();
        assert_eq!(self.publish().await, (2, 0), "{name}");
        assert_eq!(self.compare().await, Comparison::default(), "{name}");
        assert_eq!(self.publish().await, (0, 2), "{name} sends nothing again");

        let styles = self.local.join("css/parts/site.css");
        fs::write(&styles, "body { margin: 0 }").expect("file");
        let found = self.compare().await;
        let [changed] = found.differences.as_slice() else {
            panic!("{name}: {found:?}");
        };
        assert_eq!(
            (changed.path.as_str(), changed.state),
            ("css/parts/site.css", State::Changed),
            "{name}"
        );

        // The time in the listing has to be the one the upload asks about.
        let seen = Replace::Only(changed.server.expect("on the server"));
        let job = self.upload_to(&styles, "css/parts/site.css", seen);
        self.send(job).await;
        assert_eq!(self.compare().await, Comparison::default(), "{name}");
    }

    /// Someone else writes the server file between the comparison and the upload.
    async fn keep_a_server_file_changed_meanwhile(&mut self) {
        let name = self.name.clone();
        let styles = self.local.join("css/parts/site.css");
        fs::write(&styles, "body { margin: 1px }").expect("file");
        let found = self.compare().await;
        let [changed] = found.differences.as_slice() else {
            panic!("{name}: {found:?}");
        };
        let seen = Replace::Only(changed.server.expect("on the server"));
        let theirs = self.local.join("index.html");
        let other = self.upload_to(&theirs, "css/parts/site.css", Replace::Any);
        self.send(other).await;

        let mine = self.upload_to(&styles, "css/parts/site.css", seen);
        let refused = self
            .files
            .transfer(mine, Arc::new(Control::default()))
            .await;

        assert!(
            matches!(refused, Err(RemoteError::Changed(Some(found))) if found.size == 4),
            "{name}: {refused:?}"
        );
        let again = self.upload_to(&styles, "css/parts/site.css", Replace::Any);
        self.send(again).await;
    }

    /// What must not be entered or written on this PC is only listed.
    async fn check_left_out(&mut self) {
        let hostile = self.upload_to(&self.local.join("index.html"), "CON", Replace::Any);
        self.send(hostile).await;

        let found = self.compare().await;

        let expected = [
            ("CON".to_owned(), Skip::UnsafeName),
            ("loop".to_owned(), Skip::LinkedFolder),
        ];
        assert_eq!(found.left_out, expected, "{}", self.name);
        assert_eq!(found.differences, [], "{}", self.name);
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn sftp_finds_a_change_deep_down_and_sends_only_that() {
    let server = Sandbox::new(test_server::SSH_PORT).await;
    let mut site = Site::new(&server.files, &server.folder, &server.local, "openssh");

    site.publish_and_change().await;
    site.keep_a_server_file_changed_meanwhile().await;

    let link = site.server.join("loop").expect("name");
    server.link(&link, &site.server).await;
    site.check_left_out().await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn ftp_finds_a_change_deep_down_and_sends_only_that() {
    for server in ALL.into_iter().chain([PUREFTPD]) {
        let account = Account::new(server).await;
        let name = format!("{} {:?}", server.service, server.protocol);
        let mut site = Site::new(&account.files, &account.folder, &account.local, &name);

        site.publish_and_change().await;
        site.keep_a_server_file_changed_meanwhile().await;

        account.shell("ln -s . site/loop");
        site.check_left_out().await;
    }
}

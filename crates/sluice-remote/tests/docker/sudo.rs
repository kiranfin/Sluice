//! Reading, writing and following as root on the `openssh` server, with `sudo` and `sudo-rs`,
//! with a password and without one.

use std::{fs, sync::Arc};

use secrecy::SecretString;
use sluice_core::{RemotePath, ServerId, Stamp, Store, Vault, VersionRules};
use sluice_remote::{
    Control, ExecutionEvent, Finish, Job, Keep, NoRoot, Receipt, RemoteError, Replace, Writing,
};
use tokio::time::{Duration, sleep, timeout};

use crate::{
    commands::ran,
    logs::{nothing_stays, running},
    support::{Proxy, Sandbox, pattern},
    test_server,
};

/// The accounts that are asked for their password, one per kind of sudo.
const ASKED: [&str; 2] = [test_server::SUDO_USER, test_server::SUDO_RS_USER];
const MEGABYTE: usize = 1024 * 1024;

async fn account(user: &str) -> Sandbox {
    Sandbox::for_user(test_server::SSH_PORT, user).await
}

fn give(sandbox: &Sandbox, password: &str) {
    let password = SecretString::from(password.to_owned());
    assert!(sandbox.files.root_password(Some(password)));
}

/// Runs a line in the folder of the sandbox and expects it to work.
async fn shell(sandbox: &Sandbox, line: &str) -> String {
    let ran = ran(&sandbox.files, line, Some(sandbox.folder.clone())).await;
    assert_eq!(ran.finish, Finish::Code(0), "{line}: {}", ran.errors);
    ran.output
}

/// The same as root, for an account that may.
async fn as_root(sandbox: &Sandbox, line: &str) -> String {
    let password = test_server::PASSWORD;
    shell(
        sandbox,
        &format!("echo {password} | sudo -S -p '' sh -c '{line}'"),
    )
    .await
}

async fn transfer(sandbox: &Sandbox, job: Job) -> Result<Receipt, RemoteError> {
    sandbox
        .files
        .transfer(job, Arc::new(Control::default()))
        .await
}

async fn read(sandbox: &Sandbox, path: &RemotePath) -> Result<(Vec<u8>, Receipt), RemoteError> {
    let to = sandbox.local.0.join("back");
    let from = path.clone();
    let receipt = transfer(
        sandbox,
        Job::Download {
            from,
            to: to.clone(),
            root: true,
        },
    )
    .await?;
    Ok((fs::read(to).expect("copy"), receipt))
}

fn upload(sandbox: &Sandbox, content: &[u8], to: &RemotePath, replace: Replace) -> Job {
    Job::Upload {
        from: sandbox.local.file("new", content),
        to: to.clone(),
        writing: Writing::Root,
        replace,
        keep: None,
    }
}

fn path(sandbox: &Sandbox, name: &str) -> RemotePath {
    sandbox.folder.join(name).expect("name")
}

/// A file of root in the folder of the account, with `content`.
async fn root_file(sandbox: &Sandbox, name: &str, content: &[u8], mode: u32) -> RemotePath {
    let target = path(sandbox, name);
    let from = sandbox.local.file("first", content);
    transfer(sandbox, Sandbox::upload(&from, &target))
        .await
        .expect("uploaded");
    as_root(
        sandbox,
        &format!("chown root:root {name} && chmod {mode} {name}"),
    )
    .await;
    target
}

/// Owner, rights and kind of every name in the folder, hidden ones too.
async fn listed(sandbox: &Sandbox) -> String {
    shell(
        sandbox,
        "stat -c \"%n %U:%G %a %F\" -- * .[!.]* 2>/dev/null || true",
    )
    .await
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_file_of_root_is_read_and_replaced_through_its_link_once_the_password_fits() {
    for user in ASKED {
        let sandbox = account(user).await;
        let old = pattern(MEGABYTE);
        root_file(&sandbox, "conf", &old, 640).await;
        let link = path(&sandbox, "link");
        sandbox.link(&link, &path(&sandbox, "conf")).await;

        let without = read(&sandbox, &link).await.expect_err("no password yet");
        assert!(
            matches!(without, RemoteError::NeedsRootPassword { rejected: false }),
            "{user}: {without}"
        );
        give(&sandbox, "wrong");
        let wrong = read(&sandbox, &link).await.expect_err("wrong password");
        assert!(
            matches!(wrong, RemoteError::NeedsRootPassword { rejected: true }),
            "{user}: {wrong}"
        );
        assert!(!sandbox.files.knows_root_password(), "forgotten");

        give(&sandbox, test_server::PASSWORD);
        let (content, seen) = read(&sandbox, &link).await.expect("read");
        assert_eq!(content, old, "{user}");
        let new = pattern(MEGABYTE / 2 + 3);
        let replace = Replace::Only(seen.server);
        let job = upload(&sandbox, &new, &link, replace);
        let receipt = transfer(&sandbox, job).await.expect("written");

        assert_eq!(receipt.server.size, new.len() as u64);
        assert_eq!(read(&sandbox, &link).await.expect("read").0, new, "{user}");
        let names = listed(&sandbox).await;
        assert!(names.contains("conf root:root 640 regular file"), "{names}");
        assert!(names.contains("symbolic link"), "{names}");
        assert!(!names.contains(".sluice-"), "{names}");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_file_that_changed_stays_and_the_old_content_is_kept_on_this_pc() {
    let sandbox = account(test_server::SUDO_USER).await;
    let target = root_file(&sandbox, "conf", b"old", 600).await;
    give(&sandbox, test_server::PASSWORD);
    let stale = Stamp {
        size: 99,
        modified: Some(1),
    };

    let job = upload(&sandbox, b"new", &target, Replace::Only(stale));
    let refused = transfer(&sandbox, job).await.expect_err("changed");
    assert!(
        matches!(refused, RemoteError::Changed(Some(_))),
        "{refused}"
    );

    let keep = Keep {
        vault: Vault::new(Store::new(sandbox.local.0.join("data"))),
        server: ServerId("test".into()),
        rules: VersionRules::default(),
    };
    let job = Job::Upload {
        from: sandbox.local.file("new", b"newer"),
        to: target.clone(),
        writing: Writing::Root,
        replace: Replace::Any,
        keep: Some(keep.clone()),
    };
    transfer(&sandbox, job).await.expect("written");

    let versions = keep.vault.list().expect("list");
    let kept: Vec<Vec<u8>> = versions
        .of(&keep.server, target.as_str())
        .map(|one| fs::read(keep.vault.content(one)).expect("version"))
        .collect();
    assert_eq!(kept, [b"old".to_vec()]);
    assert_eq!(read(&sandbox, &target).await.expect("read").0, b"newer");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_broken_sudoers_file_is_refused_and_nothing_stays() {
    let sandbox = account(test_server::FREE_SUDO_USER).await;
    let name = format!("sluice-it-{}", sluice_core::unique_id());
    let file = format!("/etc/sudoers.d/{name}");
    shell(
        &sandbox,
        &format!("sudo sh -c 'echo \"# nothing\" > {file} && chmod 440 {file}'"),
    )
    .await;
    let target = RemotePath::parse(&file);

    let job = upload(&sandbox, b"this is (( no rule\n", &target, Replace::Any);
    let refused = transfer(&sandbox, job).await.expect_err("broken");

    assert!(
        matches!(refused, RemoteError::BrokenSudoers(_)),
        "{refused}"
    );
    assert_eq!(
        read(&sandbox, &target).await.expect("read").0,
        b"# nothing\n"
    );
    let left = shell(&sandbox, "sudo ls -A /etc/sudoers.d").await;
    assert!(!left.contains(".sluice-"), "{left}");
    shell(&sandbox, &format!("sudo rm {file}")).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_cut_connection_leaves_the_old_file_and_nothing_else() {
    let sandbox = account(test_server::SUDO_USER).await;
    let target = root_file(&sandbox, "conf", b"old", 600).await;
    let proxy = Proxy::cutting_after(2 * MEGABYTE).await;
    let cut = Sandbox::for_user(proxy.port, test_server::SUDO_USER).await;
    give(&cut, test_server::PASSWORD);

    let job = upload(&cut, &pattern(8 * MEGABYTE), &target, Replace::Any);
    let lost = transfer(&cut, job).await.expect_err("cut");

    assert!(matches!(lost, RemoteError::Disconnected), "{lost}");
    assert!(proxy.has_cut());
    give(&sandbox, test_server::PASSWORD);
    // The server notices the cut on its own, which takes a moment.
    for _ in 0..50 {
        if !listed(&sandbox).await.contains(".sluice-") {
            break;
        }
        sleep(Duration::from_millis(100)).await;
    }
    assert!(!listed(&sandbox).await.contains(".sluice-"));
    assert_eq!(read(&sandbox, &target).await.expect("read").0, b"old");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_account_without_a_password_for_sudo_is_asked_for_none() {
    let sandbox = account(test_server::FREE_SUDO_USER).await;
    let target = path(&sandbox, "conf");
    shell(
        &sandbox,
        "echo old > conf && sudo chown root: conf && sudo chmod 600 conf",
    )
    .await;

    let (content, seen) = read(&sandbox, &target).await.expect("read");
    assert_eq!(content, b"old\n");
    let job = upload(&sandbox, b"new\n", &target, Replace::Only(seen.server));
    transfer(&sandbox, job).await.expect("written");

    assert_eq!(read(&sandbox, &target).await.expect("read").0, b"new\n");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn who_may_not_use_sudo_or_has_none_is_told_so() {
    let sandbox = account(test_server::USER).await;
    let target = path(&sandbox, "conf");
    give(&sandbox, test_server::PASSWORD);
    let refused = read(&sandbox, &target).await.expect_err("not allowed");
    assert!(
        matches!(refused, RemoteError::NoRoot(NoRoot::NotAllowed)),
        "{refused}"
    );

    let busybox = Sandbox::new(test_server::BUSYBOX_PORT).await;
    let missing = read(&busybox, &path(&busybox, "conf"))
        .await
        .expect_err("no sudo there");
    assert!(
        matches!(missing, RemoteError::NoRoot(NoRoot::Missing)),
        "{missing}"
    );
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_file_of_root_is_followed_until_it_is_let_go_and_nothing_stays() {
    for user in ASKED {
        let sandbox = account(user).await;
        let target = root_file(&sandbox, "app.log", b"first\n", 600).await;
        give(&sandbox, test_server::PASSWORD);

        let mut execution = sandbox
            .files
            .follow_as_root(target.clone())
            .await
            .expect("followed");
        let mut said = Vec::new();
        let first = async {
            while !said.ends_with(b"first\n") {
                match execution.events.next().await {
                    Some(ExecutionEvent::Output { bytes, .. }) => said.extend(bytes),
                    other => panic!("{user}: {other:?}"),
                }
            }
        };
        timeout(Duration::from_secs(30), first)
            .await
            .expect("in time");
        assert_ne!(running(&sandbox, target.as_str()).await, "0\n", "{user}");
        execution.input.close();
        let end = async {
            while !matches!(
                execution.events.next().await,
                None | Some(ExecutionEvent::Ended(_))
            ) {}
        };
        timeout(Duration::from_secs(30), end).await.expect("ends");

        nothing_stays(&sandbox, target.as_str()).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_sudo_that_waits_for_a_password_is_ended() {
    let sandbox = account(test_server::SUDO_USER).await;
    let target = path(&sandbox, "conf");

    for _ in 0..3 {
        let asked = read(&sandbox, &target).await.expect_err("no password");
        assert!(
            matches!(asked, RemoteError::NeedsRootPassword { .. }),
            "{asked}"
        );
    }

    // Its arguments name the file, which only this test has.
    nothing_stays(&sandbox, target.as_str()).await;
}

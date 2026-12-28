//! Listing, unpacking and packing against the Docker servers, one with GNU programs and
//! `zip`, one with the programs of `BusyBox`.

use std::time::Duration;

use sluice_core::{ArchiveContents, ArchiveKind, IgnoreRules, Refusal, RemotePath};
use sluice_remote::{
    ArchiveEvent, ArchiveEvents, ArchiveFailure, Listed, PackJob, RemoteError, UnpackJob,
};
use tokio::time::timeout;

use crate::{commands::ran, logs::nothing_stays, support::Sandbox, test_server};

const SERVERS: [u16; 2] = [test_server::SSH_PORT, test_server::BUSYBOX_PORT];
const PATIENCE: Duration = Duration::from_secs(60);

/// A folder with names that are hard to carry, a link and something ignored.
const SITE: &str = r#"mkdir -p shop/css shop/node_modules && echo hi > shop/index.html && echo x > 'shop/css/über uns.css' && echo q > "shop/it's \"here\".txt" && echo n > shop/node_modules/x.js && ln -s index.html shop/start"#;

/// `shop/` with `index.html`, made by `zip`.
const PLAIN_ZIP: &str = "UEsDBAoAAAAAAAphm10AAAAAAAAAAAAAAAAFABwAc2hvcC9VVAkAA7P/MGuz/zBrdXgLAAEE6AMAAAToAwAAUEsDBAoAAAAAAAphm116em/tAwAAAAMAAAAPABwAc2hvcC9pbmRleC5odG1sVVQJAAOz/zBrs/8wa3V4CwABBOgDAAAE6AMAAGhpClBLAQIeAwoAAAAAAAphm10AAAAAAAAAAAAAAAAFABgAAAAAAAAAEAD9QQAAAABzaG9wL1VUBQADs/8wa3V4CwABBOgDAAAE6AMAAFBLAQIeAwoAAAAAAAphm116em/tAwAAAAMAAAAPABgAAAAAAAEAAAC0gT8AAABzaG9wL2luZGV4Lmh0bWxVVAUAA7P/MGt1eAsAAQToAwAABOgDAABQSwUGAAAAAAIAAgCgAAAAiwAAAAAA";

/// The same with `shop/out`, a link to `/etc`.
const OUT_ZIP: &str = "UEsDBAoAAAAAAAphm10AAAAAAAAAAAAAAAAFABwAc2hvcC9VVAkAA7P/MGuz/zBrdXgLAAEE6AMAAAToAwAAUEsDBAoAAAAAAAphm12v5eEIBAAAAAQAAAAIABwAc2hvcC9vdXRVVAkAA7P/MGuz/zBrdXgLAAEE6AMAAAToAwAAL2V0Y1BLAwQKAAAAAAAKYZtdenpv7QMAAAADAAAADwAcAHNob3AvaW5kZXguaHRtbFVUCQADs/8wa7P/MGt1eAsAAQToAwAABOgDAABoaQpQSwECHgMKAAAAAAAKYZtdAAAAAAAAAAAAAAAABQAYAAAAAAAAABAA/UEAAAAAc2hvcC9VVAUAA7P/MGt1eAsAAQToAwAABOgDAABQSwECHgMKAAAAAAAKYZtdr+XhCAQAAAAEAAAACAAYAAAAAAAAAAAA/6E/AAAAc2hvcC9vdXRVVAUAA7P/MGt1eAsAAQToAwAABOgDAABQSwECHgMKAAAAAAAKYZtdenpv7QMAAAADAAAADwAYAAAAAAABAAAAtIGFAAAAc2hvcC9pbmRleC5odG1sVVQFAAOz/zBrdXgLAAEE6AMAAAToAwAAUEsFBgAAAAADAAMA7gAAANEAAAAAAA==";

/// Runs a line in the folder of the sandbox, which has to go well.
async fn shell(sandbox: &Sandbox, line: &str) -> String {
    let done = ran(&sandbox.files, line, Some(sandbox.folder.clone())).await;
    assert_eq!(done.errors, "", "{line}");
    done.output
}

/// What a job reports last, and whether it ever said how far it is.
async fn end(mut events: ArchiveEvents) -> (ArchiveEvent, bool) {
    let mut counted = false;
    let reading = async {
        loop {
            match events.next().await.expect("an end is told") {
                ArchiveEvent::Progress { done, total } => counted |= done <= total,
                end => return end,
            }
        }
    };
    let end = timeout(PATIENCE, reading).await.expect("the job ends");
    (end, counted)
}

async fn listed(sandbox: &Sandbox, archive: &str) -> Listed {
    let listing = sandbox
        .files
        .list_archive(sandbox.folder.clone(), archive.to_owned());
    timeout(PATIENCE, listing)
        .await
        .expect("listed in time")
        .expect("asked")
}

async fn contents(sandbox: &Sandbox, archive: &str) -> (ArchiveContents, String) {
    match listed(sandbox, archive).await {
        Listed::Ready {
            contents,
            stamp,
            free,
        } => {
            assert!(free.is_some_and(|free| free > 0));
            (contents, stamp)
        }
        Listed::Not(failure) => panic!("{failure:?}"),
    }
}

async fn unpack_job(sandbox: &Sandbox, archive: &str, target: &str) -> UnpackJob {
    let (contents, stamp) = contents(sandbox, archive).await;
    UnpackJob {
        folder: sandbox.folder.clone(),
        archive: archive.to_owned(),
        stamp,
        target: target.to_owned(),
        only_folder: contents.only_folder,
        entries: contents.entries,
    }
}

async fn unpack(sandbox: &Sandbox, job: UnpackJob) -> ArchiveEvent {
    end(sandbox.files.unpack(job).events).await.0
}

fn pack_job(folder: &RemotePath, names: &[&str], target: &str) -> PackJob {
    PackJob {
        folder: folder.clone(),
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        target: target.to_owned(),
        kind: ArchiveKind::of(target).expect("an archive name"),
        left_out: IgnoreRules::parse(""),
    }
}

/// Every entry below `folder`, sorted, links with a mark.
async fn tree(sandbox: &Sandbox, folder: &str) -> String {
    let line = format!(
        r#"cd '{folder}' && find . -mindepth 1 | sort | while IFS= read -r p; do if [ -L "$p" ]; then echo "$p@"; else echo "$p"; fi; done"#
    );
    shell(sandbox, &line).await
}

/// No hidden folder or file of a job is left.
async fn nothing_hidden(sandbox: &Sandbox) {
    assert_eq!(
        shell(sandbox, "ls -A | grep -c sluice || true").await,
        "0\n"
    );
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn packed_files_come_back_in_a_new_folder() {
    for (port, endings) in [
        (test_server::SSH_PORT, &[".tar.gz", ".zip"][..]),
        (test_server::BUSYBOX_PORT, &[".tar.gz"][..]),
    ] {
        let sandbox = Sandbox::new(port).await;
        shell(&sandbox, SITE).await;
        for ending in endings {
            let archive = format!("shop{ending}");
            let job = pack_job(&sandbox.folder, &["shop"], &archive);
            let (event, counted) = end(sandbox.files.pack(job).events).await;
            assert!(matches!(event, ArchiveEvent::Done), "{port} {event:?}");
            assert!(counted, "{port}");

            let (listed, _) = contents(&sandbox, &archive).await;
            assert_eq!(listed.only_folder.as_deref(), Some("shop"), "{port}");

            let target = format!("out{ending}");
            let job = unpack_job(&sandbox, &archive, &target).await;
            let event = unpack(&sandbox, job).await;
            assert!(matches!(event, ArchiveEvent::Done), "{port} {event:?}");
            // Everything in "shop" is directly in the new folder.
            let there = tree(&sandbox, &target).await;
            assert_eq!(there, tree(&sandbox, "shop").await, "{port} {ending}");
        }
        nothing_hidden(&sandbox).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn ignored_names_stay_out_when_asked() {
    for (port, archive) in [
        (test_server::SSH_PORT, "a.zip"),
        (test_server::SSH_PORT, "a.tgz"),
        (test_server::BUSYBOX_PORT, "a.tar.gz"),
    ] {
        let sandbox = Sandbox::new(port).await;
        shell(&sandbox, SITE).await;
        shell(&sandbox, "echo one > -rf && echo two > two").await;
        let mut job = pack_job(&sandbox.folder, &["shop", "-rf", "two"], archive);
        job.left_out = IgnoreRules::parse("NODE_modules, t?o");
        let event = end(sandbox.files.pack(job).events).await.0;
        assert!(matches!(event, ArchiveEvent::Done), "{port} {event:?}");

        let job = unpack_job(&sandbox, archive, "out").await;
        assert!(matches!(unpack(&sandbox, job).await, ArchiveEvent::Done));
        let there = tree(&sandbox, "out").await;
        assert!(
            there.contains("./-rf\n") && there.contains("./two\n"),
            "{there}"
        );
        assert!(!there.contains("node_modules"), "{there}");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_name_that_would_be_read_as_two_packs_nothing_else() {
    // Line by line, "shop/x\n.env" would take the ".env" beside the folder along.
    let site = r#"mkdir shop && echo secret > .env && echo y > "shop/$(printf 'x\n.env')""#;
    for (port, archive) in [
        (test_server::SSH_PORT, "a.zip"),
        (test_server::BUSYBOX_PORT, "a.tar.gz"),
    ] {
        let sandbox = Sandbox::new(port).await;
        shell(&sandbox, site).await;
        let job = pack_job(&sandbox.folder, &["shop"], archive);
        let event = end(sandbox.files.pack(job).events).await.0;
        assert!(
            matches!(
                event,
                ArchiveEvent::Failed(ArchiveFailure::Refused(Refusal::ControlName(_)))
            ),
            "{port} {event:?}"
        );
        assert_eq!(shell(&sandbox, "ls -A").await, ".env\nshop\n", "{port}");
    }

    // GNU tar takes its list apart by zero bytes, and packs the name as it is.
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    shell(&sandbox, site).await;
    let job = pack_job(&sandbox.folder, &["shop"], "a.tar.gz");
    let event = end(sandbox.files.pack(job).events).await.0;
    assert!(matches!(event, ArchiveEvent::Done), "{event:?}");
    let there = shell(&sandbox, "tar -tzf a.tar.gz --quoting-style=escape").await;
    assert!(
        !there
            .lines()
            .any(|line| line.ends_with(" .env") || line == ".env")
    );
    assert_eq!(there.lines().count(), 2, "{there}");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn nothing_that_is_there_is_replaced() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        shell(&sandbox, SITE).await;
        shell(
            &sandbox,
            "tar -czf a.tar.gz shop && mkdir taken && echo old > b.tar.gz",
        )
        .await;

        let job = unpack_job(&sandbox, "a.tar.gz", "taken").await;
        let event = unpack(&sandbox, job).await;
        let taken =
            |event: &ArchiveEvent| matches!(event, ArchiveEvent::Failed(ArchiveFailure::Taken));
        assert!(taken(&event), "{port} {event:?}");
        assert_eq!(tree(&sandbox, "taken").await, "", "{port}");

        let job = pack_job(&sandbox.folder, &["shop"], "b.tar.gz");
        let event = end(sandbox.files.pack(job).events).await.0;
        assert!(taken(&event), "{port} {event:?}");
        assert_eq!(shell(&sandbox, "cat b.tar.gz").await, "old\n");

        // The archive that was listed is not the one that is there now.
        let job = unpack_job(&sandbox, "a.tar.gz", "new").await;
        shell(&sandbox, "echo x >> a.tar.gz").await;
        let event = unpack(&sandbox, job).await;
        assert!(
            matches!(event, ArchiveEvent::Failed(ArchiveFailure::Changed)),
            "{port} {event:?}"
        );
        nothing_hidden(&sandbox).await;
    }
}

async fn refusal(sandbox: &Sandbox, archive: &str) -> Refusal {
    match listed(sandbox, archive).await {
        Listed::Not(ArchiveFailure::Refused(refusal)) => refusal,
        other => panic!("{archive}: {other:?}"),
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_archive_that_leads_out_is_refused() {
    // Only the `tar` of GNU writes names that lead out when told to.
    let sandbox = Sandbox::new(test_server::SSH_PORT).await;
    shell(
        &sandbox,
        "mkdir in && echo x > x && cd in && tar -czPf ../up.tar.gz ../x && \
         tar -czPf ../root.tar.gz /etc/hostname",
    )
    .await;
    for archive in ["up.tar.gz", "root.tar.gz"] {
        let out = refusal(&sandbox, archive).await;
        assert!(matches!(out, Refusal::Outside(_)), "{out:?}");
    }

    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        shell(
            &sandbox,
            "mkdir shop && ln -s /etc shop/uploads && tar -czf link.tar.gz shop && \
             echo y > \"$(printf 'a\\nb')\" && tar -czf line.tar.gz a*",
        )
        .await;
        let out = refusal(&sandbox, "link.tar.gz").await;
        assert!(
            matches!(&out, Refusal::LinkOutside { target, .. } if target == "/etc"),
            "{port} {out:?}"
        );
        // GNU shows the line break, the one of `BusyBox` splits the line at it.
        let line = refusal(&sandbox, "line.tar.gz").await;
        assert!(
            matches!(line, Refusal::ControlName(_) | Refusal::Unreadable(_)),
            "{port} {line:?}"
        );
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_link_that_a_zip_hides_is_found_after_unpacking() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        let write = format!(
            "echo {PLAIN_ZIP} | base64 -d > plain.zip && echo {OUT_ZIP} | base64 -d > out.zip"
        );
        shell(&sandbox, &write).await;

        let job = unpack_job(&sandbox, "plain.zip", "plain").await;
        let event = unpack(&sandbox, job).await;
        assert!(matches!(event, ArchiveEvent::Done), "{port} {event:?}");
        assert_eq!(tree(&sandbox, "plain").await, "./index.html\n", "{port}");

        let job = unpack_job(&sandbox, "out.zip", "out").await;
        let event = unpack(&sandbox, job).await;
        assert!(
            matches!(
                &event,
                ArchiveEvent::Failed(ArchiveFailure::Refused(Refusal::LinkOutside {
                    link,
                    target
                })) if link == "out" && target == "/etc"
            ),
            "{port} {event:?}"
        );
        assert_eq!(shell(&sandbox, "ls | grep -c '^out$' || true").await, "0\n");
        nothing_hidden(&sandbox).await;
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn stopping_leaves_nothing_behind() {
    for (port, archive) in [
        (test_server::SSH_PORT, "big.tar.gz"),
        (test_server::SSH_PORT, "big.zip"),
        (test_server::BUSYBOX_PORT, "big.tar.gz"),
    ] {
        let sandbox = Sandbox::new(port).await;
        shell(&sandbox, "truncate -s 4G big").await;
        for let_go in [false, true] {
            let job = pack_job(&sandbox.folder, &["big"], archive);
            let mut job = sandbox.files.pack(job);
            let started = timeout(PATIENCE, job.events.next()).await.expect("in time");
            assert!(
                matches!(started, Some(ArchiveEvent::Progress { total: 1, .. })),
                "{port} {started:?}"
            );
            if let_go {
                drop(job);
            } else {
                job.stopper.stop();
                let event = end(job.events).await.0;
                assert!(matches!(event, ArchiveEvent::Stopped), "{port} {event:?}");
            }
            nothing_stays(&sandbox, sandbox.folder.as_str()).await;
            assert_eq!(shell(&sandbox, "ls -A").await, "big\n", "{port}");
        }
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_login_without_commands_cannot() {
    let sandbox = Sandbox::for_user(test_server::SSH_PORT, test_server::FILES_USER).await;
    let listing = listed(&sandbox, "a.zip").await;
    assert!(
        matches!(
            listing,
            Listed::Not(ArchiveFailure::Remote(RemoteError::NoShell))
        ),
        "{listing:?}"
    );
    let job = pack_job(&sandbox.folder, &["a"], "a.zip");
    let event = end(sandbox.files.pack(job).events).await.0;
    assert!(
        matches!(
            event,
            ArchiveEvent::Failed(ArchiveFailure::Remote(RemoteError::NoShell))
        ),
        "{event:?}"
    );
}

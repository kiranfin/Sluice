//! Searching against the Docker servers, one with GNU programs, one with the ones of
//! `BusyBox`, and those where nothing can be run.

use std::time::Duration;

use sluice_core::{IgnoreRules, LookIn, RemotePath, SearchHit, SearchQuestion, unique_id};
use sluice_remote::{SearchEnd, SearchEvent, Searching};
use tokio::time::{sleep, timeout};

use crate::{
    commands::ran,
    logs::{nothing_stays, running},
    support::Sandbox,
    test_server,
};

const SERVERS: [u16; 2] = [test_server::SSH_PORT, test_server::BUSYBOX_PORT];

/// Files that hold the word, among some that must not be found: a binary one, a big one,
/// an ignored one, one behind a link and one that is not allowed.
const SITE: &str = r#"mkdir -p site/node_modules site/closed 'site/Needle folder' && cd site && printf '<h1>Needle</h1>\nplain\na needle.* [x]\n' > index.html && echo 'ÜBER needle' > über.txt && printf 'needle\0\n' > bin.dat && { echo needle; head -c 21000000 /dev/zero | tr '\0' a; } > big.log && echo needle > node_modules/needle.js && echo needle > "$(printf 'odd\nneedle')" && echo nothing > "it's \"needle\".md" && echo needle > closed/needle.txt && chmod 000 closed && ln -s . loop"#;

/// What one search reported.
struct Found {
    hits: Vec<SearchHit>,
    names_only: bool,
    end: SearchEnd,
    refused: usize,
}

async fn read(mut searching: Searching) -> Found {
    let (mut hits, mut names_only) = (Vec::new(), false);
    let reading = async {
        loop {
            match searching.next().await.expect("an end is told") {
                SearchEvent::NamesOnly => names_only = true,
                SearchEvent::Hit(hit) => hits.push(hit),
                SearchEvent::Ended(report) => return report,
            }
        }
    };
    let report = timeout(Duration::from_secs(60), reading)
        .await
        .expect("the search ends");
    hits.sort_by_key(shown);
    Found {
        hits,
        names_only,
        end: report.end,
        refused: report.refused,
    }
}

fn question(text: &str, look_in: LookIn) -> SearchQuestion {
    SearchQuestion {
        text: text.into(),
        look_in,
        case_matters: false,
        left_out: IgnoreRules::default(),
    }
}

/// The hit as one short text: the path below the searched folder and the line number.
fn shown(hit: &SearchHit) -> String {
    let path = hit.path().as_str();
    let path = path.split_once("/site/").map_or(path, |(_, below)| below);
    match hit {
        SearchHit::Name { kind, .. } => format!("{path} {kind:?}"),
        SearchHit::Line { number, .. } => format!("{path}:{number}"),
    }
}

async fn site(port: u16) -> (Sandbox, RemotePath) {
    let sandbox = Sandbox::new(port).await;
    let made = ran(&sandbox.files, SITE, Some(sandbox.folder.clone())).await;
    assert_eq!(made.errors, "", "the files are made");
    let site = sandbox.folder.join("site").expect("name");
    (sandbox, site)
}

async fn find(sandbox: &Sandbox, folder: &RemotePath, question: SearchQuestion) -> Found {
    read(sandbox.files.search(folder.clone(), question)).await
}

fn all(found: &Found) -> Vec<String> {
    found.hits.iter().map(shown).collect()
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn names_are_found_with_folders_and_hostile_letters() {
    for port in SERVERS {
        let (sandbox, site) = site(port).await;
        let found = find(&sandbox, &site, question("needle", LookIn::Names)).await;
        assert_eq!(
            all(&found),
            [
                "Needle folder Folder",
                "it's \"needle\".md File",
                "odd\nneedle File",
            ],
            "{port}"
        );
        assert!(matches!(found.end, SearchEnd::Complete), "{port}");
        assert_eq!((found.refused, found.names_only), (1, false), "{port}");

        let found = find(&sandbox, &site, question("ÜBER*", LookIn::Names)).await;
        assert_eq!(all(&found), ["über.txt File"], "{port}");

        let mut exact = question("needle", LookIn::Names);
        exact.case_matters = true;
        exact.left_out = IgnoreRules::parse("");
        let found = find(&sandbox, &site, exact).await;
        assert_eq!(found.hits.len(), 3, "{port}: {:?}", all(&found));
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn contents_are_read_as_fixed_text() {
    for port in SERVERS {
        let (sandbox, site) = site(port).await;
        let found = find(&sandbox, &site, question("needle", LookIn::Contents)).await;
        assert_eq!(
            all(&found),
            [
                "index.html:1",
                "index.html:3",
                "odd\nneedle:1",
                "über.txt:1"
            ],
            "{port}"
        );
        assert!(matches!(found.end, SearchEnd::Complete), "{port}");
        assert_eq!(found.refused, 1, "{port}");

        // Umlauts fold too, and nothing in the text is read as a pattern.
        let found = find(&sandbox, &site, question("über NEEDLE", LookIn::Contents)).await;
        assert_eq!(all(&found), ["über.txt:1"], "{port}");
        let found = find(&sandbox, &site, question("e.* [x]", LookIn::Contents)).await;
        assert_eq!(all(&found), ["index.html:3"], "{port}");

        let mut exact = question("Needle", LookIn::Contents);
        exact.case_matters = true;
        let found = find(&sandbox, &site, exact).await;
        let [SearchHit::Line { number, line, .. }] = &found.hits[..] else {
            panic!("{port}: {:?}", all(&found));
        };
        assert_eq!((*number, line.as_str()), (1, "<h1>Needle</h1>"), "{port}");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_folder_that_is_a_link_is_searched() {
    for port in SERVERS {
        let (sandbox, site) = site(port).await;
        let through = site.join("loop").expect("name");
        let found = find(&sandbox, &through, question("über", LookIn::Names)).await;
        assert_eq!(found.hits.len(), 1, "{port}: {:?}", all(&found));
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn nothing_stays_behind_once_a_search_is_let_go() {
    for port in SERVERS {
        let sandbox = Sandbox::new(port).await;
        // Only there to be found in the arguments of the programs.
        let marker = format!("/sluice-{}", unique_id());
        for look_in in [LookIn::Contents, LookIn::Names] {
            let mut everywhere = question("no file holds this", look_in);
            everywhere.left_out = IgnoreRules::parse(&marker);
            let searching = sandbox.files.search(RemotePath::root(), everywhere);
            if look_in == LookIn::Contents {
                while running(&sandbox, &marker).await == "0\n" {
                    sleep(Duration::from_millis(20)).await;
                }
            }
            drop(searching);
            nothing_stays(&sandbox, &marker).await;
        }
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn letting_go_ends_the_reading_of_files_too() {
    // The `grep` of `BusyBox` is run file by file by a shell that `find` started, which is the
    // one that could be left over. GNU `grep` is done with these files before anyone looks.
    let sandbox = Sandbox::new(test_server::BUSYBOX_PORT).await;
    let many = "seq 1 20000 | xargs touch";
    ran(&sandbox.files, many, Some(sandbox.folder.clone())).await;
    // Also in the arguments of whatever reads the files. The slash is what keeps the count
    // from finding itself.
    let text = format!("/sluice-{}", unique_id());
    let searching = sandbox
        .files
        .search(sandbox.folder.clone(), question(&text, LookIn::Contents));
    while running(&sandbox, &text).await == "0\n" {
        sleep(Duration::from_millis(20)).await;
    }
    // Until a batch of files is in the middle of being read.
    sleep(Duration::from_millis(500)).await;
    assert_ne!(running(&sandbox, &text).await, "0\n", "over already");
    drop(searching);
    nothing_stays(&sandbox, &text).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn without_commands_only_names_are_looked_at() {
    let sandbox = Sandbox::for_user(test_server::SSH_PORT, test_server::FILES_USER).await;
    let folder = sandbox.folder.join("needle folder").expect("name");
    sandbox.files.make_folder(folder).await.expect("made");

    let found = find(&sandbox, &sandbox.folder, question("needle", LookIn::Names)).await;
    assert!(found.names_only);
    assert!(matches!(found.end, SearchEnd::Complete), "{:?}", found.end);
    assert_eq!(found.hits.len(), 1);

    let found = find(&sandbox, &sandbox.folder, question("x", LookIn::Contents)).await;
    assert!(found.names_only);
    assert!(
        matches!(found.end, SearchEnd::NeedsShell),
        "{:?}",
        found.end
    );
}

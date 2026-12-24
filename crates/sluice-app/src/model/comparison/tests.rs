use sluice_core::Stamp;

use super::*;

fn line(path: &str, state: State) -> Difference {
    let stamp = |size| {
        Some(Stamp {
            size,
            modified: Some(100),
        })
    };
    Difference {
        path: path.to_owned(),
        kind: EntryKind::File,
        state,
        local: stamp(2).filter(|_| state != State::ServerOnly),
        server: stamp(3).filter(|_| state != State::New),
        contains: None,
    }
}

fn review() -> Review {
    let lines = vec![
        line("css/new.css", State::New),
        line("changed.txt", State::Changed),
        line("newer.txt", State::ServerNewer),
        line("only.txt", State::ServerOnly),
    ];
    Review::new(PathBuf::from("site"), RemotePath::parse("/www"), lines)
}

fn paths<'a>(lines: impl Iterator<Item = &'a Difference>) -> Vec<&'a str> {
    lines.map(|one| one.path.as_str()).collect()
}

#[test]
fn only_new_and_changed_are_ticked_and_nothing_is_marked_for_deletion() {
    let review = review();

    assert_eq!(paths(review.uploads()), ["css/new.css", "changed.txt"]);
    assert_eq!(review.deletions().count(), 0);
}

#[test]
fn the_two_actions_never_share_a_line() {
    let mut review = review();
    review.toggle("only.txt");
    review.toggle("newer.txt");

    assert_eq!(
        paths(review.uploads()),
        ["css/new.css", "changed.txt", "newer.txt"]
    );
    assert_eq!(paths(review.deletions()), ["only.txt"]);
}

#[test]
fn the_tick_for_all_leaves_newer_and_server_only_lines_alone() {
    let mut review = review();
    assert_eq!(review.covered(), (2, 2));

    review.toggle_covered();
    assert_eq!(review.ticked(), (0, 0));

    review.toggle_covered();
    assert_eq!(review.covered(), (2, 2));
    assert_eq!(review.ticked(), (2, 0));
}

#[test]
fn a_filter_keeps_the_ticks_and_says_what_it_hides() {
    let mut review = review();

    review.set_filter(Some(State::ServerNewer));

    assert_eq!(paths(review.shown()), ["newer.txt"]);
    assert_eq!(review.ticked(), (2, 2));
}

#[test]
fn removing_the_last_shown_line_shows_all_again() {
    let mut review = review();
    review.set_filter(Some(State::ServerOnly));
    review.toggle("only.txt");

    review.remove(&HashSet::from(["only.txt".to_owned()]));

    assert_eq!(review.filter(), None);
    assert_eq!((review.count(None), review.ticked()), (3, (2, 0)));
}

#[test]
fn an_upload_only_replaces_what_was_compared() {
    let mut review = review();
    review.toggle("newer.txt");

    let plan = review.plan();

    let replaced: Vec<_> = plan
        .files
        .iter()
        .map(|file| match &file.job {
            Job::Upload { to, replace, .. } => (to.as_str(), *replace == Replace::Nothing),
            Job::Download { .. } => ("", false),
        })
        .collect();
    assert_eq!(
        replaced,
        [
            ("/www/css/new.css", true),
            ("/www/changed.txt", false),
            ("/www/newer.txt", false),
        ]
    );
    assert_eq!(
        plan.folders,
        [Folder::Server(RemotePath::parse("/www/css"))]
    );
    assert_eq!(plan.newer_targets().collect::<Vec<_>>(), ["newer.txt"]);
}

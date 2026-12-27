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

fn server(path: &str) -> RemotePath {
    RemotePath::parse(path)
}

#[test]
fn a_line_under_way_loses_its_tick_and_cannot_get_one() {
    let mut review = review();

    review.mark_under_way(&[server("/www/changed.txt")]);
    review.toggle("changed.txt");

    assert!(review.is_under_way("changed.txt"));
    assert_eq!(paths(review.uploads()), ["css/new.css"]);
    assert_eq!(review.covered(), (1, 1));
}

#[test]
fn a_folder_around_an_upload_is_under_way_and_its_temporary_file_is_no_line() {
    let folder = Difference {
        kind: EntryKind::Folder,
        ..line("old", State::ServerOnly)
    };
    let lines = vec![
        folder,
        line("css/.sluice-1.part", State::ServerOnly),
        line("js/.sluice-2.part", State::ServerOnly),
        line("css/kept.part", State::ServerOnly),
    ];
    let mut review = Review::new(PathBuf::from("site"), server("/www"), lines);

    review.mark_under_way(&[server("/www/old/a.txt"), server("/www/css/b.css")]);

    assert_eq!(
        paths(review.shown()),
        ["old", "js/.sluice-2.part", "css/kept.part"]
    );
    assert!(review.is_under_way("old"));
    assert!(!review.is_under_way("css/kept.part"));
}

#[test]
fn a_line_is_free_again_once_its_upload_is_gone() {
    let mut review = review();
    review.mark_under_way(&[server("/www/changed.txt"), server("/elsewhere/newer.txt")]);

    review.mark_under_way(&[]);

    assert!(!review.is_under_way("changed.txt"));
    assert!(!review.is_ticked("changed.txt"));
}

#[test]
fn what_has_arrived_is_no_difference_any_more() {
    let lines = vec![
        line("a.txt", State::Changed),
        line(".sluice-1.part", State::ServerOnly),
        line("b.txt", State::New),
    ];
    let mut review = Review::new(PathBuf::from("site"), server("/www"), lines);

    review.arrived(&[server("/www/a.txt")]);

    assert_eq!(paths(review.shown()), ["b.txt"]);
}

#[test]
fn only_files_with_two_versions_can_be_compared() {
    let mut review = review();
    let comparable = review.shown().filter(|line| review.can_differ(line));
    assert_eq!(paths(comparable), ["changed.txt", "newer.txt"]);

    review.mark_under_way(&[server("/www/changed.txt")]);

    let comparable = review.shown().filter(|line| review.can_differ(line));
    assert_eq!(paths(comparable), ["newer.txt"]);
}

#[test]
fn pulling_down_the_ticks_gives_every_line_what_the_first_one_becomes() {
    // Shown in this order: two ticked lines, then two without a tick.
    let mut review = review();
    let before = review.ticks();

    review.sweep_ticks(&before, Some((2, 3)));
    assert_eq!(review.ticked(), (4, 0));
    // Pulled back up, the line left behind is as it was.
    review.sweep_ticks(&before, Some((2, 2)));
    assert_eq!(review.ticked(), (3, 0));
    // Started on a ticked line, the pull takes ticks away, upwards too.
    review.sweep_ticks(&before, Some((1, 0)));
    assert_eq!(review.ticked(), (0, 0));
    review.sweep_ticks(&before, None);
    assert_eq!(review.ticks(), before);
}

#[test]
fn a_pull_starting_below_the_last_line_ticks_nothing() {
    let mut review = review();
    let before = review.ticks();

    review.sweep_ticks(&before, Some((9, 0)));
    assert_eq!(review.ticks(), before);
}

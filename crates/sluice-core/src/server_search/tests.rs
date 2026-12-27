use super::*;

fn question(text: &str, look_in: LookIn) -> SearchQuestion {
    SearchQuestion {
        text: text.to_owned(),
        look_in,
        case_matters: false,
        left_out: IgnoreRules::default(),
    }
}

fn line(path: &str, number: u64) -> SearchHit {
    SearchHit::Line {
        path: RemotePath::parse(path),
        number,
        line: String::new(),
    }
}

#[test]
fn part_of_a_name_is_enough_until_a_star_is_typed() {
    let part = question("log", LookIn::Names);
    assert!(part.takes_name("Catalog.php"));
    let whole = question("*.log", LookIn::Names);
    assert!(whole.takes_name("x.LOG"));
    assert!(!whole.takes_name("x.log.1"));
    assert!(question("a?[b]", LookIn::Names).takes_name("xa?[b]"));
}

#[test]
fn capitals_count_only_when_asked_for() {
    let mut asked = question("Über", LookIn::Names);
    assert!(asked.takes_name("über.txt"));
    asked.case_matters = true;
    assert!(!asked.takes_name("über.txt"));
    assert_eq!(asked.spellings(), ["Über", "Über", "Über"]);
}

#[test]
fn only_the_star_keeps_its_meaning_for_find() {
    let asked = question(r"a?[1]\*.txt", LookIn::Names);
    assert_eq!(asked.find_pattern(), r"a\?\[1\]\\*.txt");
    assert_eq!(question("index", LookIn::Names).find_pattern(), "*index*");
}

#[test]
fn ignored_names_keep_their_stars() {
    let patterns = question("x", LookIn::Names).left_out_patterns();
    assert_eq!(patterns, [".git", "node_modules", ".env*"]);
}

#[test]
fn busybox_gets_the_common_ways_of_writing() {
    let spellings = question("äPfel", LookIn::Contents).spellings();
    assert_eq!(spellings, ["äpfel", "ÄPFEL", "Äpfel"]);
}

#[test]
fn nothing_but_stars_is_nothing_to_look_for() {
    assert!(question("", LookIn::Names).is_empty());
    assert!(question("**", LookIn::Names).is_empty());
    assert!(!question("a*", LookIn::Names).is_empty());
}

#[test]
fn marks_follow_the_pieces_of_a_name_and_every_time_in_a_line() {
    let name = question("in*ml", LookIn::Names).marks("Index.html");
    assert_eq!(name, [0..2, 8..10]);
    let text = question("ab", LookIn::Contents).marks("ab AB xab");
    assert_eq!(text, [0..2, 3..5, 7..9]);
    let small = question("x", LookIn::Contents).marks("İx");
    assert_eq!(small.first(), Some(&(2..3)));
}

#[test]
fn a_long_line_is_cut_around_the_text() {
    let asked = question("needle", LookIn::Contents);
    let long = format!("{}needle{}", "a".repeat(1000), "b".repeat(1000));
    let cut = asked.cut_line(&long);
    assert_eq!(cut.chars().count(), MOST_LINE_LETTERS);
    assert_eq!(cut.find("needle"), Some(LETTERS_BEFORE));
    assert_eq!(asked.cut_line("short\r"), "short");
    let missing = asked.cut_line(&"é".repeat(400));
    assert_eq!(missing.chars().count(), MOST_LINE_LETTERS);
}

#[test]
fn one_file_gives_at_most_its_share() {
    let mut count = HitCount::default();
    let taken = (0..80).filter(|&at| count.takes(&line("/a", at))).count();
    assert_eq!(taken, MOST_HITS_IN_FILE);
    assert!(count.takes(&line("/b", 1)));
}

#[test]
fn a_full_search_takes_nothing_more() {
    let mut count = HitCount::default();
    for at in 0..MOST_HITS {
        assert!(!count.is_full());
        assert!(count.takes(&line(&format!("/{at}"), 1)));
    }
    assert!(count.is_full());
    assert!(!count.takes(&line("/more", 1)));
}

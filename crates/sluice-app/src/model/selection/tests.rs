use super::*;

fn shown() -> Vec<Entry> {
    ["a", "b", "c", "d"]
        .map(|name| Entry::file(name, 1, None))
        .into()
}

fn names(selection: &Selection) -> String {
    selection.names.iter().map(String::as_str).collect()
}

#[test]
fn a_plain_click_replaces_and_ctrl_adds_or_removes() {
    let (shown, mut selection) = (shown(), Selection::default());
    selection.pick("a", Pick::Only, &shown);
    selection.pick("c", Pick::Only, &shown);
    assert_eq!(names(&selection), "c");
    selection.pick("a", Pick::Toggle, &shown);
    assert_eq!(names(&selection), "ac");
    selection.pick("c", Pick::Toggle, &shown);
    assert_eq!(names(&selection), "a");
}

#[test]
fn shift_selects_from_the_last_plain_click() {
    let (shown, mut selection) = (shown(), Selection::default());
    selection.pick("c", Pick::Only, &shown);
    selection.pick("a", Pick::Range, &shown);
    assert_eq!(names(&selection), "abc");
    selection.pick("d", Pick::Range, &shown);
    assert_eq!(names(&selection), "cd");
}

#[test]
fn a_renamed_entry_stays_selected() {
    let (shown, mut selection) = (shown(), Selection::default());
    selection.pick("b", Pick::Only, &shown);
    selection.renamed("b", "z");
    assert_eq!(names(&selection), "z");
    selection.renamed("a", "y");
    assert_eq!(names(&selection), "z");
}

#[test]
fn arrow_keys_stop_at_the_ends_and_extend_with_shift() {
    let (shown, mut selection) = (shown(), Selection::default());
    assert_eq!(selection.step(1, Some(Pick::Only), &shown), Some(0));
    assert_eq!(selection.step(-1, Some(Pick::Only), &shown), Some(0));
    assert_eq!(selection.step(1, Some(Pick::Range), &shown), Some(1));
    assert_eq!(names(&selection), "ab");
    assert_eq!(Selection::default().step(1, Some(Pick::Only), &[]), None);
}

#[test]
fn home_and_end_go_to_the_ends_and_a_page_does_not_pass_them() {
    let (shown, mut selection) = (shown(), Selection::default());
    assert_eq!(
        selection.step(TO_THE_END, Some(Pick::Only), &shown),
        Some(3)
    );
    assert_eq!(selection.step(-2, Some(Pick::Range), &shown), Some(1));
    assert_eq!(names(&selection), "bcd");
    assert_eq!(
        selection.step(-TO_THE_END, Some(Pick::Only), &shown),
        Some(0)
    );
    assert_eq!(selection.step(10, Some(Pick::Only), &shown), Some(3));
    assert_eq!(
        Selection::default().step(-1, Some(Pick::Only), &shown),
        Some(3)
    );
}

#[test]
fn the_keys_can_move_without_selecting_and_then_add_to_the_selection() {
    let (shown, mut selection) = (shown(), Selection::default());
    selection.pick("a", Pick::Only, &shown);
    selection.step(2, None, &shown);
    assert_eq!(names(&selection), "a");
    assert_eq!(selection.cursor(), Some("c"));
    selection.pick("c", Pick::Toggle, &shown);
    assert_eq!(names(&selection), "ac");
}

fn framed(before: &str, rows: (usize, usize), how: Frame) -> String {
    let shown = shown();
    let mut selection = Selection::default();
    for name in before.chars() {
        selection.pick(&name.to_string(), Pick::Toggle, &shown);
    }
    names(&Selection::framed(&selection, rows, how, &shown))
}

#[test]
fn a_frame_replaces_adds_or_flips_as_the_keys_say() {
    for (how, expected) in [
        (Frame::Replace, "bc"),
        (Frame::Add, "abc"),
        (Frame::Flip, "ac"),
    ] {
        assert_eq!(framed("ab", (1, 2), how), expected, "{how:?}");
        // Pulled upwards, the same rows are touched.
        assert_eq!(framed("ab", (2, 1), how), expected, "{how:?}");
    }
}

#[test]
fn a_frame_below_the_last_row_touches_only_the_rows_it_reaches() {
    assert_eq!(framed("a", (7, 9), Frame::Replace), "");
    assert_eq!(framed("a", (7, 9), Frame::Add), "a");
    assert_eq!(framed("a", (7, 9), Frame::Flip), "a");
    assert_eq!(framed("", (9, 2), Frame::Replace), "cd");
    assert_eq!(framed("", (0, usize::MAX), Frame::Replace), "abcd");
    let nothing = Selection::framed(&Selection::default(), (0, 3), Frame::Add, &[]);
    assert!(nothing.is_empty());
}

#[test]
fn ctrl_counts_over_shift() {
    assert_eq!(Frame::held(false, false), Frame::Replace);
    assert_eq!(Frame::held(false, true), Frame::Add);
    assert_eq!(Frame::held(true, false), Frame::Flip);
    assert_eq!(Frame::held(true, true), Frame::Flip);
}

#[test]
fn after_a_frame_the_keys_go_on_from_the_row_under_the_pointer() {
    let shown = shown();
    let mut framed = Selection::framed(&Selection::default(), (3, 1), Frame::Replace, &shown);
    assert_eq!(framed.cursor(), Some("b"));
    framed.step(-1, Some(Pick::Range), &shown);
    assert_eq!(names(&framed), "abcd");
}

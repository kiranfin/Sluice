use super::*;
use crate::LevelFilter;

fn shown(view: &LogView) -> Vec<&str> {
    (0..view.len())
        .filter_map(|index| view.row(index))
        .map(|row| row.text)
        .collect()
}

fn errors() -> LogFilter {
    LogFilter {
        levels: LevelFilter::Errors,
        words: String::new(),
    }
}

#[test]
fn a_paused_view_stands_still_and_counts_what_comes() {
    let mut view = LogView::default();
    view.push(b"one\n", false);
    view.toggle_pause();
    view.push(b"two\nthree\n", false);

    assert!(view.is_paused());
    assert_eq!((shown(&view), view.waiting()), (vec!["one"], 2));

    view.toggle_pause();
    assert_eq!(
        (shown(&view), view.waiting()),
        (vec!["one", "two", "three"], 0)
    );
}

#[test]
fn a_new_filter_chooses_the_rows_anew_and_keeps_new_ones_out() {
    let mut view = LogView::default();
    view.push(b"[error] a\nplain\n", false);
    let (epoch, _) = view.place();

    view.set_filter(errors());
    view.push(b"more\n[error] b\n", false);

    assert_eq!(shown(&view), ["[error] a", "[error] b"]);
    assert_eq!(view.place().0, epoch + 1);
    assert!(view.has_lines());
}

#[test]
fn a_filter_also_narrows_the_paused_lines() {
    let mut view = LogView::default();
    view.push(b"[error] a\nplain\n", false);
    view.toggle_pause();
    view.push(b"[error] later\n", false);

    view.set_filter(errors());

    assert_eq!(shown(&view), ["[error] a"]);
}

#[test]
fn rows_of_dropped_lines_leave_at_the_front_and_are_counted() {
    let mut view = LogView::default();
    for number in 0..10_003 {
        view.push(format!("line {number}\n").as_bytes(), false);
    }
    assert_eq!(view.len(), 10_000);
    assert_eq!(view.place().1, 3);
    assert_eq!(shown(&view).first(), Some(&"line 3"));
}

#[test]
fn the_clipboard_gets_the_shown_lines_without_the_notes() {
    let mut view = LogView::default();
    view.push(b"one\n", false);
    view.again();
    view.push(b"two\n", false);

    assert_eq!(view.last_note(), None);
    assert_eq!(view.len(), 3);
    assert_eq!(view.text(), "one\ntwo");
}

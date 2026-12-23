use super::*;

fn bindings() -> [Binding; 3] {
    let binding = |id, reach, default| Binding { id, reach, default };
    [
        binding("new-tab", Reach::Window, Some(Chord::ctrl("t"))),
        binding("upload", Reach::Files, Some(Chord::ctrl("u"))),
        binding("delete", Reach::Files, Some(Chord::plain("delete"))),
    ]
}

#[test]
fn what_is_written_is_read_again() {
    for chord in [
        Chord::ctrl_shift("u"),
        Chord::plain("f5"),
        Chord::ctrl("+"),
        Chord::ctrl(","),
    ] {
        assert_eq!(Chord::parse(&chord.text()), Some(chord));
    }
    assert_eq!(Chord::pressed("Ö", true, false), Chord::ctrl("ö"));
    assert_eq!(Chord::parse("ctrl+"), None);
}

#[test]
fn a_letter_needs_control_and_so_does_everything_caught_by_the_window() {
    let bare = Chord::plain("u");
    assert_eq!(bare.check(Reach::Files), Err(Unusable::NeedsControl));
    let delete = Chord::plain("delete");
    assert_eq!(delete.check(Reach::Files), Ok(()));
    assert_eq!(delete.check(Reach::Window), Err(Unusable::NeedsControl));
    assert_eq!(Chord::plain("f3").check(Reach::Window), Ok(()));
}

#[test]
fn keys_that_move_through_the_app_stay_as_they_are() {
    for chord in [
        Chord::plain("escape"),
        Chord::ctrl("enter"),
        Chord::plain("down"),
        Chord::plain("tab"),
        Chord::ctrl("c"),
        Chord::ctrl_shift("tab"),
    ] {
        assert_eq!(chord.check(Reach::Files), Err(Unusable::Fixed), "{chord:?}");
    }
    assert_eq!(Chord::ctrl("tab").check(Reach::Window), Ok(()));
}

#[test]
fn a_key_moves_from_whoever_had_it() {
    let all = bindings();
    let [tab, upload, _] = &all;
    let mut shortcuts = Shortcuts::default();

    let lost = shortcuts.assign(tab, Some(Chord::ctrl("u")), &all);

    assert_eq!(lost, Ok(vec!["upload"]));
    assert_eq!(shortcuts.keys(tab), Some(Chord::ctrl("u")));
    assert_eq!(shortcuts.keys(upload), None);
}

#[test]
fn going_back_to_the_default_leaves_nothing_behind() {
    let all = bindings();
    let [_, upload, _] = &all;
    let mut shortcuts = Shortcuts::default();

    shortcuts.assign(upload, None, &all).unwrap();
    assert_eq!(shortcuts.keys(upload), None);
    shortcuts
        .assign(upload, upload.default.clone(), &all)
        .unwrap();

    assert!(shortcuts.is_default());
}

#[test]
fn a_refused_key_changes_nothing() {
    let all = bindings();
    let [tab, ..] = &all;
    let mut shortcuts = Shortcuts::default();

    let refused = shortcuts.assign(tab, Some(Chord::plain("delete")), &all);

    assert_eq!(refused, Err(Unusable::NeedsControl));
    assert!(shortcuts.is_default());
}

#[test]
fn a_hand_written_key_that_would_get_in_the_way_is_not_used() {
    let [tab, upload, _] = &bindings();
    let written = r#"{"new-tab":"t","upload":"ctrl+t"}"#;
    let shortcuts: Shortcuts = serde_json::from_str(written).unwrap();

    // "t" alone would swallow typing, and its default now belongs to the upload.
    assert_eq!(shortcuts.keys(tab), None);
    assert_eq!(shortcuts.keys(upload), Some(Chord::ctrl("t")));
}

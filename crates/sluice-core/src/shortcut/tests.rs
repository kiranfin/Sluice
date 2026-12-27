use super::*;

fn bindings() -> [Binding; 3] {
    let binding = |id, reach, default| Binding {
        id,
        reach,
        default,
        second: None,
    };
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

/// The terminal with its two keys, and something that has none.
fn with_two_keys() -> [Binding; 2] {
    let terminal = Binding {
        id: "terminal",
        reach: Reach::Window,
        default: Some(Chord::ctrl("ö")),
        second: Some(Chord::ctrl_shift("t")),
    };
    let other = Binding {
        id: "other",
        reach: Reach::Window,
        default: None,
        second: None,
    };
    [terminal, other]
}

#[test]
fn both_defaults_work_until_the_user_sets_a_key_of_their_own() {
    let all = with_two_keys();
    let [terminal, _] = &all;
    let mut shortcuts = Shortcuts::default();
    assert_eq!(
        shortcuts.all_keys(terminal),
        [Chord::ctrl("ö"), Chord::ctrl_shift("t")]
    );

    assert_eq!(
        shortcuts.assign(terminal, Some(Chord::ctrl("j")), &all),
        Ok(Vec::new())
    );
    assert_eq!(shortcuts.all_keys(terminal), [Chord::ctrl("j")]);

    assert_eq!(
        shortcuts.assign(terminal, Some(Chord::ctrl("ö")), &all),
        Ok(Vec::new())
    );
    assert_eq!(shortcuts.all_keys(terminal).len(), 2);
    assert!(shortcuts.is_default());
}

#[test]
fn a_default_given_to_something_else_leaves_the_other_one() {
    for (given, kept) in [
        (Chord::ctrl_shift("t"), Chord::ctrl("ö")),
        (Chord::ctrl("ö"), Chord::ctrl_shift("t")),
    ] {
        let all = with_two_keys();
        let [terminal, other] = &all;
        let mut shortcuts = Shortcuts::default();

        let lost = shortcuts.assign(other, Some(given.clone()), &all);

        assert_eq!(lost, Ok(vec!["terminal"]));
        assert_eq!(shortcuts.all_keys(terminal), [kept]);
        assert_eq!(shortcuts.keys(other), Some(given));
    }
}

#[test]
fn losing_the_last_key_leaves_none() {
    let all = with_two_keys();
    let [terminal, other] = &all;
    let mut shortcuts = Shortcuts::default();

    for chord in [Chord::ctrl_shift("t"), Chord::ctrl("ö")] {
        shortcuts.assign(other, Some(chord), &all).unwrap();
    }

    // The second change took the key away from `other` again, so it is free for both.
    assert_eq!(shortcuts.all_keys(other), [Chord::ctrl("ö")]);
    assert_eq!(shortcuts.all_keys(terminal), [Chord::ctrl_shift("t")]);
}

#[test]
fn a_new_default_never_takes_a_key_the_user_gave_to_something_else() {
    let new_keys = [
        Chord::plain("f1"),
        Chord::plain("f3"),
        Chord::plain("f9"),
        Chord::ctrl("n"),
        Chord::ctrl("b"),
        Chord::ctrl("o"),
        Chord::ctrl("p"),
        Chord::ctrl("1"),
        Chord::ctrl("2"),
        Chord::ctrl("3"),
        Chord::ctrl_shift("d"),
        Chord::ctrl_shift("h"),
        Chord::ctrl_shift("l"),
        Chord::ctrl_shift("t"),
    ];
    for chord in new_keys {
        let newer = Binding {
            id: "newer",
            reach: Reach::Window,
            default: Some(chord.clone()),
            second: None,
        };
        let written = format!(r#"{{"upload":"{}"}}"#, chord.text());
        let shortcuts: Shortcuts = serde_json::from_str(&written).unwrap();
        assert_eq!(shortcuts.keys(&newer), None, "{chord:?}");
    }
}

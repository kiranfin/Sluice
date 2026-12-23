use super::*;

/// A data folder below the system temp folder, removed when dropped.
struct Data(PathBuf);

impl Data {
    fn new() -> Self {
        let id = sluice_core::ServerId::new().0;
        let path = std::env::temp_dir().join(format!("sluice-schemes-{id}"));
        fs::create_dir_all(path.join(FOLDER)).unwrap();
        Self(path)
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(FOLDER).join(file), text).unwrap();
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn own(name: &str) -> Appearance {
    Appearance {
        scheme: ColorScheme::Own(name.into()),
        ..Appearance::default()
    }
}

#[test]
fn a_file_changes_only_the_colors_it_names() {
    let data = Data::new();
    data.write("wald.json", r##"{"base":"hell","bg":"#102030"}"##);

    let (schemes, broken) = OwnSchemes::read(&data.0);

    assert!(broken.is_empty(), "{broken:?}");
    assert_eq!(schemes.names().collect::<Vec<_>>(), ["wald"]);
    let colors = schemes.palette(&own("wald"));
    let hell = Palette::load(&ColorScheme::Hell, Accent::Neutral);
    assert_eq!(colors.bg, gpui_kit::rgb(0x10_2030));
    assert_eq!(colors.text, hell.text);
}

#[test]
fn a_misspelt_or_broken_file_is_named_and_not_used() {
    let data = Data::new();
    data.write("typo.json", r##"{"backgroud":"#102030"}"##);
    data.write("half.json", "{");
    data.write("notes.txt", "not a scheme");

    let (schemes, broken) = OwnSchemes::read(&data.0);

    assert_eq!(broken, ["half", "typo"]);
    assert_eq!(schemes.names().count(), 0);
    assert!(!schemes.has(&ColorScheme::Own("typo".into())));
}

#[test]
fn a_missing_scheme_looks_like_graphit() {
    let (schemes, _) = OwnSchemes::read(Path::new("there-is-no-such-folder"));

    let colors = schemes.palette(&own("gone"));

    assert_eq!(
        colors,
        Palette::load(&ColorScheme::Graphit, Accent::Neutral)
    );
}

#[test]
fn a_new_file_looks_like_the_scheme_it_was_made_from_and_replaces_none() {
    let data = Data::new();
    let none = OwnSchemes::default();

    let (first, _) = none.create(&data.0, &ColorScheme::Aubergine).unwrap();
    let (second, _) = none.create(&data.0, &ColorScheme::Hell).unwrap();
    let (schemes, broken) = OwnSchemes::read(&data.0);

    assert_eq!([first.as_str(), second.as_str()], ["eigenes", "eigenes-2"]);
    assert!(broken.is_empty(), "{broken:?}");
    let aubergine = Palette::load(&ColorScheme::Aubergine, Accent::Neutral);
    assert_eq!(schemes.palette(&own("eigenes")), aubergine);
}

#[test]
fn an_accent_lies_over_an_own_scheme_too() {
    let data = Data::new();
    data.write("wald.json", r##"{"bg":"#102030"}"##);
    let (schemes, _) = OwnSchemes::read(&data.0);
    let mut look = own("wald");
    look.accent = Accent::Peach;

    let peach = Palette::load(&ColorScheme::Graphit, Accent::Peach);

    assert_eq!(schemes.palette(&look).primary, peach.primary);
}

use super::*;

fn filled() -> Draft {
    Draft {
        host: " web.example.net ".into(),
        user: "deploy".into(),
        ..Draft::default()
    }
}

#[test]
fn a_missing_name_and_port_get_defaults() {
    let profile = filled().profile(None, 2).unwrap();
    assert_eq!(profile.name, "web.example.net");
    assert_eq!(profile.port, 22);
    assert_eq!(profile.color, 2);
    assert_eq!(profile.login, Login::Password);
    assert_eq!(profile.remote_dir, None);
}

#[test]
fn says_what_is_missing() {
    let without = |change: fn(&mut Draft)| {
        let mut draft = filled();
        change(&mut draft);
        draft.profile(None, 0).err()
    };
    assert_eq!(without(|d| d.host.clear()), Some(strings::NEED_HOST));
    assert_eq!(without(|d| d.user.clear()), Some(strings::NEED_USER));
    assert_eq!(without(|d| d.port = "0".into()), Some(strings::NEED_PORT));
    assert_eq!(
        without(|d| d.port = "70000".into()),
        Some(strings::NEED_PORT)
    );
    let key = without(|d| d.login = LoginChoice::KeyFile);
    assert_eq!(key, Some(strings::NEED_KEY));
}

#[test]
fn another_protocol_brings_its_port_and_drops_the_key_file() {
    let mut draft = filled();
    draft.login = LoginChoice::KeyFile;
    draft.port = "22".into();

    assert_eq!(draft.switch(Protocol::Ftps), Some("21".into()));
    assert_eq!(draft.login, LoginChoice::Password);

    draft.port = "2121".into();
    assert_eq!(draft.switch(Protocol::Ftp), None, "an unusual port stays");
    draft.port.clear();
    assert_eq!(draft.profile(None, 0).unwrap().port, 21);
}

#[test]
fn another_protocol_drops_the_jump_host() {
    let mut draft = filled();
    draft.jump = Some(ServerId("door".into()));
    assert_eq!(draft.profile(None, 0).unwrap().jump, draft.jump);

    draft.switch(Protocol::Ftps);

    assert_eq!(draft.profile(None, 0).unwrap().jump, None);
}

#[test]
fn editing_keeps_identity_look_and_history() {
    let mut saved = filled().profile(None, 3).unwrap();
    saved.last_connected = Some(5);
    let mut draft = Draft::of(&saved);
    draft.ask = true;

    let changed = draft.profile(Some(&saved), 0).unwrap();

    assert_eq!(changed.id, saved.id);
    assert_eq!((changed.color, changed.last_connected), (3, Some(5)));
    assert_eq!(changed.login, Login::Ask);
}

#[test]
fn web_addresses_are_checked_and_pairs_stay_named() {
    let mut draft = filled();
    draft.web_address = " https://a.test ".into();
    draft.more_pairs = vec![FolderPair {
        name: " ".into(),
        local: r"C:\blog".into(),
        remote: "/srv/blog".into(),
        web_address: Some(String::new()),
    }];

    let profile = draft.profile(None, 0).unwrap();

    assert_eq!(profile.web_address.as_deref(), Some("https://a.test"));
    assert_eq!(profile.more_pairs[0].name, "blog");
    assert_eq!(profile.more_pairs[0].web_address, None);
    draft.more_pairs[0].web_address = Some("javascript:alert(1)".into());
    assert_eq!(draft.profile(None, 0).err(), Some(strings::BAD_WEB_ADDRESS));
}

#[test]
fn a_chosen_look_replaces_the_old_one() {
    let saved = filled().profile(None, 3).unwrap();
    let mut draft = Draft::of(&saved);
    draft.icon = ServerIcon::Cloud;
    draft.color = Some(5);

    let changed = draft.profile(Some(&saved), 0).unwrap();

    assert_eq!((changed.icon, changed.color), (ServerIcon::Cloud, 5));
}

#[test]
fn a_copy_of_a_live_server_is_live_too() {
    let mut draft = filled();
    draft.production = true;
    let saved = draft.profile(None, 0).unwrap();
    let copy = Draft::of(&saved).profile(None, 0).unwrap();
    assert!(copy.production);
}

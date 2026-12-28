use sluice_core::CommandId;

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
    draft.ticks.production = true;
    let saved = draft.profile(None, 0).unwrap();
    let copy = Draft::of(&saved).profile(None, 0).unwrap();
    assert!(copy.production);
}

fn typed(name: &str, line: &str, folder: Option<&str>) -> ServerCommand {
    ServerCommand {
        id: CommandId::new(),
        name: name.into(),
        line: line.into(),
        folder: folder.map(str::to_owned),
    }
}

#[test]
fn commands_are_trimmed_and_cards_nobody_typed_into_are_left_out() {
    let mut draft = filled();
    draft.commands = vec![typed(" Bauen ", " make ", Some("  ")), typed("", "", None)];
    let commands = draft.profile(None, 0).unwrap().commands;
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].name, "Bauen");
    assert_eq!(commands[0].line, "make");
    assert_eq!(commands[0].folder, None);
}

#[test]
fn a_command_needs_a_name_and_one_line() {
    let refused = |command| {
        let mut draft = filled();
        draft.commands = vec![command];
        draft.profile(None, 0).err()
    };
    let incomplete = Some(strings::NEED_COMMAND);
    assert_eq!(refused(typed("Bauen", "", None)), incomplete);
    assert_eq!(refused(typed("", "make", None)), incomplete);
    assert_eq!(refused(typed("", "", Some("/srv"))), incomplete);
    let control = Some(strings::BAD_COMMAND);
    assert_eq!(refused(typed("Bauen", "make\nrm x", None)), control);
}

#[test]
fn another_protocol_keeps_the_commands_it_cannot_run() {
    let mut draft = filled();
    draft.commands = vec![typed("Bauen", "make", None), typed("Halb", "", None)];
    draft.switch(Protocol::Ftps);

    let commands = draft.profile(None, 0).unwrap().commands;

    assert_eq!(
        commands.len(),
        1,
        "the unfinished one is hidden and dropped"
    );
    assert_eq!(commands[0].name, "Bauen");
}

#[test]
fn a_command_after_upload_is_kept_until_the_command_is_gone() {
    let mut draft = filled();
    draft.commands = vec![typed("Bauen", "make", None)];
    let chosen = Some(draft.commands[0].id.clone());
    draft.after_upload = chosen.clone();
    assert_eq!(draft.profile(None, 0).unwrap().after_upload, chosen);

    draft.switch(Protocol::Ftps);
    assert_eq!(
        draft.profile(None, 0).unwrap().after_upload,
        chosen,
        "hidden"
    );

    draft.commands.clear();
    assert_eq!(draft.profile(None, 0).unwrap().after_upload, None);
}

#[test]
fn upload_on_save_is_saved_only_where_it_can_work() {
    let mut draft = filled();
    draft.ticks.upload_on_save = true;
    let saved = |draft: &Draft| draft.profile(None, 0).unwrap().upload_on_save;
    assert!(!saved(&draft), "no folders are linked");

    draft.local_dir = Some(r"C:\site".into());
    draft.remote_dir = "/srv".into();
    assert!(saved(&draft));

    draft.ticks.production = true;
    assert!(!saved(&draft), "not for a live server");
}

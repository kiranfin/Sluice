use super::*;
use crate::profile::tests::profile;

fn found(name: &str, host: &str, jump: Option<&ImportedServer>) -> ImportedServer {
    let mut profile = profile(host);
    profile.name = name.into();
    profile.jump = jump.map(|jump| jump.profile.id.clone());
    ImportedServer {
        profile,
        password: None,
        locked: false,
    }
}

/// `door`, behind it `inside`, behind that `deep`, and `other` beside them.
fn offered() -> Vec<ImportedServer> {
    let door = found("door", "door.test", None);
    let inside = found("inside", "inside.test", Some(&door));
    let deep = found("deep", "deep.test", Some(&inside));
    vec![door, inside, deep, found("other", "other.test", None)]
}

fn ticked(offered: &[ImportedServer], picked: &HashSet<ServerId>) -> Vec<String> {
    let ticked = offered
        .iter()
        .filter(|entry| picked.contains(&entry.profile.id));
    ticked.map(|entry| entry.profile.name.clone()).collect()
}

#[test]
fn a_ticked_server_brings_its_jump_hosts() {
    let offered = offered();
    let mut picked = HashSet::new();

    toggle_pick(&mut picked, &offered, &offered[2].profile.id);

    assert_eq!(ticked(&offered, &picked), ["door", "inside", "deep"]);
}

#[test]
fn an_unticked_jump_host_takes_those_behind_it() {
    let offered = offered();
    let mut picked: HashSet<_> = offered.iter().map(|one| one.profile.id.clone()).collect();

    toggle_pick(&mut picked, &offered, &offered[1].profile.id);

    assert_eq!(ticked(&offered, &picked), ["door", "other"]);
}

#[test]
fn what_is_saved_is_left_out_and_named_by_its_saved_id() {
    let offered = offered();
    let mut door = profile("DOOR.test");
    door.name = "Büro".into();
    let saved = vec![door];

    let new = not_yet_saved(&offered, &saved);

    let names: Vec<&str> = new.iter().map(|one| one.profile.name.as_str()).collect();
    assert_eq!(names, ["inside", "deep", "other"]);
    assert_eq!(new[0].profile.jump.as_ref(), Some(&saved[0].id));
    assert_eq!(new[1].profile.jump.as_ref(), Some(&offered[1].profile.id));
}

#[test]
fn a_saved_server_behind_a_saved_jump_host_is_known_as_a_whole() {
    let offered = offered();
    let door = profile("door.test");
    let mut inside = profile("inside.test");
    inside.jump = Some(door.id.clone());

    let new = not_yet_saved(&offered, &[door, inside]);

    let names: Vec<&str> = new.iter().map(|one| one.profile.name.as_str()).collect();
    assert_eq!(names, ["deep", "other"]);
}

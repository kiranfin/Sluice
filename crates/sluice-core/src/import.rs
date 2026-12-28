//! Servers that other programs on this PC know: which of them are new, and which belong
//! together.

use std::{
    collections::{HashMap, HashSet},
    hash::BuildHasher,
};

use secrecy::SecretString;

use crate::{ServerId, ServerProfile};

/// A server found on this PC.
#[derive(Debug, Clone)]
pub struct ImportedServer {
    /// What Sluice would save.
    pub profile: ServerProfile,
    /// The saved password, for the Credential Manager.
    pub password: Option<SecretString>,
    /// The password is protected by a `FileZilla` master password and stays behind.
    pub locked: bool,
}

/// The entries of `found` that Sluice does not have yet. Jump hosts that are saved already are
/// named by their saved id. A jump host has to stand before those that go through it.
#[must_use]
pub fn not_yet_saved(found: &[ImportedServer], saved: &[ServerProfile]) -> Vec<ImportedServer> {
    let mut known: HashMap<ServerId, ServerId> = HashMap::new();
    let mut new = Vec::new();
    for entry in found {
        let mut entry = entry.clone();
        let jump = entry.profile.jump.as_ref();
        if let Some(saved) = jump.and_then(|jump| known.get(jump)) {
            entry.profile.jump = Some(saved.clone());
        }
        match saved.iter().find(|one| one.same_account(&entry.profile)) {
            Some(one) => {
                known.insert(entry.profile.id, one.id.clone());
            }
            None => new.push(entry),
        }
    }
    new
}

/// Ticks or unticks `id`. A ticked server brings its jump hosts along, and an unticked jump
/// host takes those that need it, so that nothing is taken over without its way.
pub fn toggle_pick<S: BuildHasher>(
    picked: &mut HashSet<ServerId, S>,
    offered: &[ImportedServer],
    id: &ServerId,
) {
    if picked.contains(id) {
        for entry in offered {
            if way(offered, &entry.profile.id).contains(&id) {
                picked.remove(&entry.profile.id);
            }
        }
    } else {
        picked.extend(way(offered, id).into_iter().cloned());
    }
}

/// `id` and the offered jump hosts before it.
fn way<'a>(offered: &'a [ImportedServer], id: &'a ServerId) -> Vec<&'a ServerId> {
    let mut way = vec![id];
    let mut next = id;
    while let Some(entry) = offered.iter().find(|entry| entry.profile.id == *next) {
        match &entry.profile.jump {
            Some(jump) if !way.contains(&jump) => {
                way.push(jump);
                next = jump;
            }
            _ => break,
        }
    }
    way
}

#[cfg(test)]
mod tests;

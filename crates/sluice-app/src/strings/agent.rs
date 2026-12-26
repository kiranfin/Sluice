//! Texts of the login with a key from an SSH agent.

use sluice_remote::RemoteError;

/// Login choice.
pub const LOGIN_AGENT: &str = "SSH-Agent";
/// Server form field.
pub const FIELD_AGENT_KEY: &str = "Schlüssel";
/// Choice that names no key.
pub const AUTOMATIC_KEY: &str = "Automatisch";
/// Note below that choice.
pub const AUTOMATIC_KEY_NOTE: &str =
    "Sluice versucht die Schlüssel des Agents der Reihe nach, höchstens 5.";
/// Note below a chosen key.
pub const ONLY_THIS_KEY: &str = "Sluice versucht nur diesen Schlüssel.";
/// Note below a chosen key that the agent does not hold now.
pub const KEY_ABSENT: &str = "Dieser Schlüssel ist gerade nicht im Agent.";
/// Note while the agents are asked.
pub const READING_KEYS: &str = "Schlüssel werden gelesen …";

/// No agent runs.
pub const NO_AGENT: &str = "Es läuft kein SSH-Agent. Starte Pageant, KeePassXC oder 1Password, \
     oder den Windows-Dienst „OpenSSH Authentication Agent“. Er ist von Haus aus abgeschaltet.";
/// An agent runs without keys.
pub const AGENT_EMPTY: &str =
    "Der SSH-Agent läuft, hat aber keinen Schlüssel. Füge dort einen hinzu.";
/// The agent did not sign.
pub const AGENT_DECLINED: &str = "Die Anfrage wurde im SSH-Agent nicht bestätigt.";

/// A key in the list: what the agent calls it, its kind and the ends of its fingerprint.
#[must_use]
pub fn agent_key_label(comment: &str, kind: &str, fingerprint: &str) -> String {
    if comment.is_empty() {
        format!("{kind}, {fingerprint}")
    } else {
        format!("{comment} ({kind}, {fingerprint})")
    }
}

/// The chosen key in the list while the agent does not hold it.
#[must_use]
pub fn absent_key_label(name: &str) -> String {
    format!("{name} (fehlt gerade im Agent)")
}

/// Why the SSH agent did not get us in, for the errors that are about it.
#[must_use]
pub fn agent_error(error: &RemoteError) -> String {
    match error {
        RemoteError::AgentEmpty => AGENT_EMPTY.to_owned(),
        RemoteError::AgentDeclined => AGENT_DECLINED.to_owned(),
        RemoteError::AgentKeyMissing(name) => key_missing(name),
        RemoteError::AgentKeysRejected {
            chosen,
            tried,
            held,
        } => keys_rejected(*chosen, *tried, *held),
        _ => NO_AGENT.to_owned(),
    }
}

/// The chosen key is not in the agent.
fn key_missing(name: &str) -> String {
    let which = if name.is_empty() {
        "Der gewählte Schlüssel".to_owned()
    } else {
        format!("Der gewählte Schlüssel „{name}“")
    };
    format!("{which} ist gerade nicht im SSH-Agent. Steckt er, oder ist er dort geladen?")
}

/// The server took none of the keys that were offered.
fn keys_rejected(chosen: bool, tried: usize, held: usize) -> String {
    if chosen {
        return "Der Server hat den gewählten Schlüssel nicht angenommen.".to_owned();
    }
    let none = "Der Server hat keinen Schlüssel aus dem SSH-Agent angenommen.";
    if tried < held {
        format!(
            "{none} Sluice hat die ersten {tried} versucht. Du kannst beim Server einen \
             bestimmten wählen."
        )
    } else {
        none.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untried_keys_are_named_only_where_there_are_some() {
        let said = |tried, held| {
            let chosen = false;
            agent_error(&RemoteError::AgentKeysRejected {
                chosen,
                tried,
                held,
            })
        };
        assert!(said(5, 7).contains("die ersten 5"));
        assert!(!said(2, 2).contains("versucht"));
    }
}

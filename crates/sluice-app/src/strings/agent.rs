//! Texts of the login with a key from an SSH agent.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_remote::RemoteError;

/// Login choice.
pub const LOGIN_AGENT: Text = Text::new("SSH-Agent", "SSH agent");
/// Server form field.
pub const FIELD_AGENT_KEY: Text = Text::new("Schlüssel", "Key");
/// Choice that names no key.
pub const AUTOMATIC_KEY: Text = Text::new("Automatisch", "Automatic");
/// Note below that choice.
pub const AUTOMATIC_KEY_NOTE: Text = Text::new(
    "Sluice versucht die Schlüssel des Agents der Reihe nach, höchstens 5.",
    "Sluice tries the keys of the agent one after the other, at most 5.",
);
/// Note below a chosen key.
pub const ONLY_THIS_KEY: Text = Text::new(
    "Sluice versucht nur diesen Schlüssel.",
    "Sluice tries only this key.",
);
/// Note below a chosen key that the agent does not hold now.
pub const KEY_ABSENT: Text = Text::new(
    "Dieser Schlüssel ist gerade nicht im Agent.",
    "This key is not in the agent right now.",
);
/// Note while the agents are asked.
pub const READING_KEYS: Text = Text::new("Schlüssel werden gelesen …", "Reading keys …");

/// No agent runs.
pub const NO_AGENT: Text = Text::new(
    "Es läuft kein SSH-Agent. Starte Pageant, KeePassXC oder 1Password, \
     oder den Windows-Dienst „OpenSSH Authentication Agent“. Er ist von Haus aus abgeschaltet.",
    "No SSH agent is running. Start Pageant, KeePassXC or 1Password, or the Windows service \
     “OpenSSH Authentication Agent”. It is turned off by default.",
);
/// An agent runs without keys.
pub const AGENT_EMPTY: Text = Text::new(
    "Der SSH-Agent läuft, hat aber keinen Schlüssel. Füge dort einen hinzu.",
    "The SSH agent is running but has no key. Add one there.",
);
/// The agent did not sign.
pub const AGENT_DECLINED: Text = Text::new(
    "Die Anfrage wurde im SSH-Agent nicht bestätigt.",
    "The request was not confirmed in the SSH agent.",
);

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
    match language() {
        German => format!("{name} (fehlt gerade im Agent)"),
        English => format!("{name} (not in the agent right now)"),
    }
}

/// Why the SSH agent did not get us in, for the errors that are about it.
#[must_use]
pub fn agent_error(error: &RemoteError) -> String {
    match error {
        RemoteError::AgentEmpty => AGENT_EMPTY.into(),
        RemoteError::AgentDeclined => AGENT_DECLINED.into(),
        RemoteError::AgentKeyMissing(name) => key_missing(name),
        RemoteError::AgentKeysRejected {
            chosen,
            tried,
            held,
        } => keys_rejected(*chosen, *tried, *held),
        _ => NO_AGENT.into(),
    }
}

/// The chosen key is not in the agent.
fn key_missing(name: &str) -> String {
    match language() {
        German => {
            let which = if name.is_empty() {
                "Der gewählte Schlüssel".to_owned()
            } else {
                format!("Der gewählte Schlüssel „{name}“")
            };
            format!("{which} ist gerade nicht im SSH-Agent. Steckt er, oder ist er dort geladen?")
        }
        English => {
            let which = if name.is_empty() {
                "The chosen key".to_owned()
            } else {
                format!("The chosen key “{name}”")
            };
            format!("{which} is not in the SSH agent right now. Is it plugged in, or loaded there?")
        }
    }
}

/// The server took none of the keys that were offered.
fn keys_rejected(chosen: bool, tried: usize, held: usize) -> String {
    if chosen {
        let refused = Text::new(
            "Der Server hat den gewählten Schlüssel nicht angenommen.",
            "The server didn't accept the chosen key.",
        );
        return refused.into();
    }
    let none = Text::new(
        "Der Server hat keinen Schlüssel aus dem SSH-Agent angenommen.",
        "The server accepted no key from the SSH agent.",
    );
    match language() {
        _ if tried >= held => none.into(),
        German => format!(
            "{none} Sluice hat die ersten {tried} versucht. Du kannst beim Server einen \
             bestimmten wählen."
        ),
        English => format!(
            "{none} Sluice tried the first {tried}. You can choose a certain one for the server."
        ),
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

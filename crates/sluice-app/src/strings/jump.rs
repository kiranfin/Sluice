//! Texts about servers behind a jump host.

use super::{Text, language};
use sluice_core::RouteError;
use sluice_core::UiLanguage::{English, German};

/// Server form field.
pub const FIELD_VIA: Text = Text::new("Verbinden über", "Connect through");
/// Choice that names no jump host.
pub const DIRECT: Text = Text::new("Direkt", "Directly");
/// The chosen jump host in the list once it has been removed.
pub const VIA_REMOVED: Text = Text::new("Entfernter Server (fehlt)", "Removed server (missing)");

/// Note below a chosen jump host.
#[must_use]
pub fn via_note(jump: &str) -> String {
    match language() {
        German => format!(
            "Sluice meldet sich zuerst bei {jump} an und geht von dort weiter. Die Adresse oben \
             gilt aus Sicht dieses Servers."
        ),
        English => format!(
            "Sluice signs in to {jump} first and goes on from there. The address above is as \
             that server sees it."
        ),
    }
}

/// Above a question of a jump host, naming where the connection is going.
#[must_use]
pub fn on_the_way_to(target: &str) -> String {
    match language() {
        German => format!("Zwischenserver auf dem Weg zu {target}"),
        English => format!("Jump host on the way to {target}"),
    }
}

/// Above a question of a server behind a jump host.
#[must_use]
pub fn reached_over(jump: &str) -> String {
    match language() {
        German => format!("Erreicht über {jump}"),
        English => format!("Reached through {jump}"),
    }
}

/// Status bar, for a server behind a jump host.
#[must_use]
pub fn connected_via(host: &str, jump: &str) -> String {
    match language() {
        German => format!("Verbunden mit {host} über {jump}"),
        English => format!("Connected to {host} through {jump}"),
    }
}

/// Anything else that went wrong at a jump host.
#[must_use]
pub fn at_jump_host(jump: &str, message: &str) -> String {
    match language() {
        German => format!("Zwischenserver „{jump}“: {message}"),
        English => format!("Jump host “{jump}”: {message}"),
    }
}

/// The jump host opens no connection for us.
#[must_use]
pub fn no_forwarding(jump: &str, target: &str) -> String {
    match language() {
        German => format!(
            "Der Zwischenserver „{jump}“ erlaubt keine Weiterleitung. Ohne sie ist „{target}“ \
             nicht erreichbar."
        ),
        English => format!(
            "The jump host “{jump}” doesn't allow forwarding. Without it “{target}” can't be \
             reached."
        ),
    }
}

/// The jump host cannot open a connection to the next server.
#[must_use]
pub fn jump_cannot_reach(jump: &str, host: &str, port: u16) -> String {
    match language() {
        German => format!("Der Zwischenserver „{jump}“ erreicht {host} auf Port {port} nicht."),
        English => format!("The jump host “{jump}” can't reach {host} on port {port}."),
    }
}

/// Why there is no way to a server.
#[must_use]
pub fn route_error(error: RouteError) -> Text {
    match error {
        RouteError::Missing => Text::new(
            "Dieser Server ist nur über einen Zwischenserver erreichbar, den es nicht mehr gibt. \
             Wähle beim Server unter „Erweitert“ bei „Verbinden über“ einen anderen Weg.",
            "This server can only be reached through a jump host that no longer exists. Choose \
             another way for the server under “Advanced” at “Connect through”.",
        ),
        RouteError::Circle => Text::new(
            "Die Zwischenserver dieses Servers führen im Kreis. Wähle beim Server unter \
             „Erweitert“ bei „Verbinden über“ einen anderen Weg.",
            "The jump hosts of this server go in a circle. Choose another way for the server \
             under “Advanced” at “Connect through”.",
        ),
        RouteError::NotSftp => Text::new(
            "Über einen Zwischenserver geht nur SFTP, auch für jeden Server auf dem Weg. Wähle \
             beim Server unter „Erweitert“ bei „Verbinden über“ einen anderen Weg.",
            "Only SFTP works through a jump host, also for every server on the way. Choose \
             another way for the server under “Advanced” at “Connect through”.",
        ),
    }
}

/// Remove dialog, before what it says anyway: who goes through this server.
#[must_use]
pub fn used_as_jump_host(names: &[&str]) -> String {
    match language() {
        German => used_german(names),
        English => used_english(names),
    }
}

fn used_german(names: &[&str]) -> String {
    let (who, they_let, them) = match names {
        [one] => (format!("{one} verbindet"), "Dieser Server lässt", "ihn"),
        [rest @ .., last] => (
            format!("{} und {last} verbinden", rest.join(", ")),
            "Diese Server lassen",
            "sie",
        ),
        [] => return String::new(),
    };
    format!(
        "{who} über diesen Server. {they_let} sich danach nicht mehr verbinden, bis du einen \
         anderen Weg wählst. Direkt verbindet Sluice {them} nicht."
    )
}

fn used_english(names: &[&str]) -> String {
    let (who, them) = match names {
        [one] => (format!("{one} connects"), "it"),
        [rest @ .., last] => (format!("{} and {last} connect", rest.join(", ")), "them"),
        [] => return String::new(),
    };
    format!(
        "{who} through this server. That no longer works afterwards, until you choose another \
         way. Sluice doesn't connect {them} directly."
    )
}

//! Texts about servers behind a jump host.

use sluice_core::RouteError;

/// Server form field.
pub const FIELD_VIA: &str = "Verbinden über";
/// Choice that names no jump host.
pub const DIRECT: &str = "Direkt";
/// The chosen jump host in the list once it has been removed.
pub const VIA_REMOVED: &str = "Entfernter Server (fehlt)";

/// Note below a chosen jump host.
#[must_use]
pub fn via_note(jump: &str) -> String {
    format!(
        "Sluice meldet sich zuerst bei {jump} an und geht von dort weiter. Die Adresse oben gilt \
         aus Sicht dieses Servers."
    )
}

/// Above a question of a jump host, naming where the connection is going.
#[must_use]
pub fn on_the_way_to(target: &str) -> String {
    format!("Zwischenserver auf dem Weg zu {target}")
}

/// Above a question of a server behind a jump host.
#[must_use]
pub fn reached_over(jump: &str) -> String {
    format!("Erreicht über {jump}")
}

/// Status bar, for a server behind a jump host.
#[must_use]
pub fn connected_via(host: &str, jump: &str) -> String {
    format!("Verbunden mit {host} über {jump}")
}

/// Anything else that went wrong at a jump host.
#[must_use]
pub fn at_jump_host(jump: &str, message: &str) -> String {
    format!("Zwischenserver „{jump}“: {message}")
}

/// The jump host opens no connection for us.
#[must_use]
pub fn no_forwarding(jump: &str, target: &str) -> String {
    format!(
        "Der Zwischenserver „{jump}“ erlaubt keine Weiterleitung. Ohne sie ist „{target}“ nicht \
         erreichbar."
    )
}

/// The jump host cannot open a connection to the next server.
#[must_use]
pub fn jump_cannot_reach(jump: &str, host: &str, port: u16) -> String {
    format!("Der Zwischenserver „{jump}“ erreicht {host} auf Port {port} nicht.")
}

/// Why there is no way to a server.
#[must_use]
pub fn route_error(error: RouteError) -> &'static str {
    match error {
        RouteError::Missing => {
            "Dieser Server ist nur über einen Zwischenserver erreichbar, den es nicht mehr gibt. \
             Wähle beim Server unter „Erweitert“ bei „Verbinden über“ einen anderen Weg."
        }
        RouteError::Circle => {
            "Die Zwischenserver dieses Servers führen im Kreis. Wähle beim Server unter \
             „Erweitert“ bei „Verbinden über“ einen anderen Weg."
        }
        RouteError::NotSftp => {
            "Über einen Zwischenserver geht nur SFTP, auch für jeden Server auf dem Weg. Wähle \
             beim Server unter „Erweitert“ bei „Verbinden über“ einen anderen Weg."
        }
    }
}

/// Remove dialog, before what it says anyway: who goes through this server.
#[must_use]
pub fn used_as_jump_host(names: &[&str]) -> String {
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

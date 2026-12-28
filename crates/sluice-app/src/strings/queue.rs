//! Texts about the queue as a whole: how fast it goes and the message once it has ended.

use super::{Text, language};
use sluice_core::TimeLeft;
use sluice_core::UiLanguage::{English, German};

use crate::model::Ended;

/// Name of the box in the settings.
pub const QUEUE_MESSAGE: Text = Text::new(
    "Windows-Meldung nach langen Übertragungen und Befehlen",
    "Windows notification after long transfers and commands",
);

/// Status bar: how many transfers are under way, how fast and for how long.
#[must_use]
pub fn under_way(count: usize, speed: Option<&str>, left: Option<TimeLeft>) -> String {
    let mut parts = vec![match (language(), count) {
        (German, 1) => "1 Übertragung".to_owned(),
        (German, _) => format!("{count} Übertragungen"),
        (English, 1) => "1 transfer".to_owned(),
        (English, _) => format!("{count} transfers"),
    }];
    parts.extend(speed.map(str::to_owned));
    parts.extend(left.map(time_left));
    parts.join(", ")
}

/// How many transfers only wait for the user to log in again.
#[must_use]
pub fn awaiting_login(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Übertragung wartet auf Anmeldung".into(),
        (German, _) => format!("{count} Übertragungen warten auf Anmeldung"),
        (English, 1) => "1 transfer is waiting for sign-in".into(),
        (English, _) => format!("{count} transfers are waiting for sign-in"),
    }
}

/// State of a running transfer with its speed.
#[must_use]
pub fn at_speed(state: &str, speed: &str) -> String {
    format!("{state}, {speed}")
}

fn time_left(left: TimeLeft) -> String {
    match language() {
        German => match left {
            TimeLeft::Soon => "gleich fertig".into(),
            TimeLeft::HalfMinute => "noch etwa 30 Sek.".into(),
            TimeLeft::Minutes(minutes) => format!("noch etwa {minutes} Min."),
            TimeLeft::Hours(hours) => format!("noch etwa {hours} Std."),
        },
        English => match left {
            TimeLeft::Soon => "almost done".into(),
            TimeLeft::HalfMinute => "about 30 sec left".into(),
            TimeLeft::Minutes(minutes) => format!("about {minutes} min left"),
            TimeLeft::Hours(hours) => format!("about {hours} h left"),
        },
    }
}

/// Heading of the message.
#[must_use]
pub fn queue_ended_title(failed: usize, waiting: usize) -> Text {
    match (failed, waiting) {
        (_, 1..) => Text::new("Sluice wartet auf dich", "Sluice is waiting for you"),
        (1.., 0) => Text::new("Übertragung mit Fehlern", "Transfer with errors"),
        (0, 0) => Text::new("Übertragung fertig", "Transfer done"),
    }
}

/// The message itself. It counts files and names the servers, never a file.
#[must_use]
pub fn queue_ended_body(ended: &Ended) -> String {
    match language() {
        German => ended_german(ended),
        English => ended_english(ended),
    }
}

fn ended_german(ended: &Ended) -> String {
    let (arrived, failed) = (ended.arrived, ended.failed);
    let names = listed(&ended.servers, "und");
    let place = match (ended.uploads, ended.downloads) {
        (true, false) => format!("auf {names}"),
        (false, true) => format!("von {names}"),
        _ => format!("({names})"),
    };
    let mut parts = Vec::new();
    if arrived > 0 {
        parts.push(format!("{} {place} angekommen", files_are(arrived)));
    }
    if failed > 0 {
        parts.push(match (arrived, failed) {
            (0, _) => format!("{} nicht {place} angekommen", files_are(failed)),
            (_, 1) => "1 ist fehlgeschlagen".to_owned(),
            _ => format!("{failed} sind fehlgeschlagen"),
        });
    }
    let waits = [
        (ended.waiting, "deine Antwort"),
        (ended.logins, "Anmeldung"),
    ];
    for (count, what) in waits.into_iter().filter(|&(count, _)| count > 0) {
        let who = match (parts.is_empty(), count) {
            (true, 1) => format!("1 Datei für {names} wartet"),
            (true, _) => format!("{count} Dateien für {names} warten"),
            (false, 1) => "1 wartet".to_owned(),
            (false, _) => format!("{count} warten"),
        };
        parts.push(format!("{who} auf {what}"));
    }
    format!("{}.", parts.join(", "))
}

fn ended_english(ended: &Ended) -> String {
    let (arrived, failed) = (ended.arrived, ended.failed);
    let names = listed(&ended.servers, "and");
    let place = match (ended.uploads, ended.downloads) {
        (true, false) => format!("on {names}"),
        (false, true) => format!("from {names}"),
        _ => format!("({names})"),
    };
    let files = |count| match count {
        1 => "1 file".to_owned(),
        _ => format!("{count} files"),
    };
    let mut parts = Vec::new();
    if arrived > 0 {
        parts.push(format!("{} arrived {place}", files(arrived)));
    }
    if failed > 0 {
        parts.push(match arrived {
            0 => format!("{} did not arrive {place}", files(failed)),
            _ => format!("{failed} failed"),
        });
    }
    let waits = [(ended.waiting, "your answer"), (ended.logins, "sign-in")];
    for (count, what) in waits.into_iter().filter(|&(count, _)| count > 0) {
        let is = if count == 1 { "is" } else { "are" };
        let who = if parts.is_empty() {
            format!("{} for {names}", files(count))
        } else {
            count.to_string()
        };
        parts.push(format!("{who} {is} waiting for {what}"));
    }
    format!("{}.", parts.join(", "))
}

fn files_are(count: usize) -> String {
    match count {
        1 => "1 Datei ist".into(),
        _ => format!("{count} Dateien sind"),
    }
}

/// Names as one reads them out: `A, B und C`.
fn listed(names: &[String], and: &str) -> String {
    match names {
        [] => String::new(),
        [name] => name.clone(),
        [first @ .., last] => format!("{} {and} {last}", first.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(counts: (usize, usize, usize), ways: (bool, bool), servers: &[&str]) -> Ended {
        let (arrived, failed, waiting) = counts;
        let (uploads, downloads) = ways;
        Ended {
            arrived,
            failed,
            waiting,
            uploads,
            downloads,
            servers: servers.iter().map(|&name| name.to_owned()).collect(),
            ..Ended::default()
        }
    }

    fn body(counts: (usize, usize, usize), ways: (bool, bool), servers: &[&str]) -> String {
        queue_ended_body(&run(counts, ways, servers))
    }

    #[test]
    fn the_status_bar_says_only_what_is_known() {
        assert_eq!(under_way(1, None, None), "1 Übertragung");
        assert_eq!(
            under_way(3, Some("4,2 MB/s"), Some(TimeLeft::Minutes(2))),
            "3 Übertragungen, 4,2 MB/s, noch etwa 2 Min."
        );
    }

    #[test]
    fn the_message_counts_files_and_names_servers() {
        assert_eq!(
            body((12, 0, 0), (true, false), &["Webseite"]),
            "12 Dateien sind auf Webseite angekommen."
        );
        assert_eq!(
            body((1, 2, 0), (false, true), &["web", "db"]),
            "1 Datei ist von web und db angekommen, 2 sind fehlgeschlagen."
        );
        assert_eq!(
            body((0, 1, 0), (true, false), &["web"]),
            "1 Datei ist nicht auf web angekommen."
        );
        assert_eq!(
            body((0, 0, 2), (true, false), &["web"]),
            "2 Dateien für web warten auf deine Antwort."
        );
        assert_eq!(
            body((3, 0, 1), (true, true), &["a", "b", "c"]),
            "3 Dateien sind (a, b und c) angekommen, 1 wartet auf deine Antwort."
        );
    }

    #[test]
    fn the_message_says_what_waits_for_a_login() {
        let mut only = run((0, 0, 0), (true, false), &["web"]);
        only.logins = 1;
        assert_eq!(
            queue_ended_body(&only),
            "1 Datei für web wartet auf Anmeldung."
        );

        let mut some = run((2, 0, 0), (true, false), &["web"]);
        some.logins = 3;
        assert_eq!(
            queue_ended_body(&some),
            "2 Dateien sind auf web angekommen, 3 warten auf Anmeldung."
        );
    }

    #[test]
    fn the_status_bar_counts_what_waits() {
        assert_eq!(awaiting_login(1), "1 Übertragung wartet auf Anmeldung");
        assert_eq!(awaiting_login(3), "3 Übertragungen warten auf Anmeldung");
    }

    #[test]
    fn the_heading_says_what_matters_most() {
        assert_eq!(queue_ended_title(0, 0).get(), "Übertragung fertig");
        assert_eq!(queue_ended_title(2, 0).get(), "Übertragung mit Fehlern");
        assert_eq!(queue_ended_title(2, 1).get(), "Sluice wartet auf dich");
    }
}

//! Why an archive was not packed or unpacked.

use sluice_core::UiLanguage::{English, German};
use sluice_core::{MOST_ARCHIVE_ENTRIES, Refusal};
use sluice_remote::ArchiveFailure;

use super::{Text, language, remote_error, server_search::grouped_digits};

/// Heading of the word that an archive stays packed.
#[must_use]
pub fn not_unpacked_title(archive: &str) -> String {
    match language() {
        German => format!("{archive} wird nicht entpackt"),
        English => format!("{archive} is not extracted"),
    }
}

/// Why an archive was not unpacked, and the entry it is about.
#[must_use]
pub fn not_unpacked(failure: &ArchiveFailure, server: &str) -> (String, Option<String>) {
    let reason = match failure {
        ArchiveFailure::Refused(refusal) => return refused(refusal),
        ArchiveFailure::Missing(program) => missing_program(server, program),
        ArchiveFailure::Changed => Text::new(
            "Das Archiv wurde inzwischen verändert. Starte das Entpacken neu.",
            "The archive has been changed in the meantime. Start extracting again.",
        )
        .into(),
        ArchiveFailure::Taken => Text::new(
            "Den Ordner gibt es inzwischen schon.",
            "The folder exists by now.",
        )
        .into(),
        ArchiveFailure::Program(said) => {
            let lead = Text::new(
                "Der Server ist damit nicht fertig geworden:",
                "The server couldn't cope with it:",
            );
            return (lead.into(), Some(said.clone()));
        }
        ArchiveFailure::Remote(error) => remote_error(error).to_string(),
    };
    (reason, None)
}

fn refused(refusal: &Refusal) -> (String, Option<String>) {
    let (reason, entry) = match refusal {
        Refusal::Outside(entry) => (
            Text::new(
                "Ein Eintrag führt aus dem Ordner hinaus:",
                "An entry leads out of the folder:",
            ),
            entry.clone(),
        ),
        Refusal::BelowNonFolder(entry) => (
            Text::new(
                "Ein Eintrag liegt unter einem anderen, der kein Ordner ist, zum Beispiel \
                 unter einem Link:",
                "An entry is below another one that is not a folder, for example below a link:",
            ),
            entry.clone(),
        ),
        Refusal::LinkOutside { link, target } => (
            Text::new(
                "Ein Link zeigt aus dem Ordner hinaus:",
                "A link points out of the folder:",
            ),
            match language() {
                German => format!("{link} zeigt auf {target}"),
                English => format!("{link} points to {target}"),
            },
        ),
        Refusal::ControlName(entry) => (
            Text::new(
                "Ein Name enthält Steuerzeichen:",
                "A name contains control characters:",
            ),
            entry.clone(),
        ),
        Refusal::Unreadable(line) => (
            Text::new(
                "Sluice kann die Liste des Inhalts nicht sicher lesen:",
                "Sluice can't read the list of contents safely:",
            ),
            line.clone(),
        ),
        Refusal::Encrypted => {
            let reason = Text::new(
                "Das Archiv ist verschlüsselt. Sluice entpackt keine verschlüsselten Archive.",
                "The archive is encrypted. Sluice doesn't extract encrypted archives.",
            );
            return (reason.into(), None);
        }
        Refusal::TooMany => {
            let most = grouped_digits(MOST_ARCHIVE_ENTRIES);
            let reason = match language() {
                German => format!("Das Archiv hat mehr als {most} Einträge."),
                English => format!("The archive has more than {most} entries."),
            };
            return (reason, None);
        }
    };
    (reason.into(), Some(entry))
}

/// The server lacks a program.
#[must_use]
pub fn missing_program(server: &str, program: &str) -> String {
    match language() {
        German => format!("Auf {server} fehlt das Programm {program}."),
        English => format!("{server} lacks the program {program}."),
    }
}

/// Why nothing was packed.
#[must_use]
pub fn not_packed(archive: &str, failure: &ArchiveFailure, server: &str) -> String {
    let reason = match failure {
        ArchiveFailure::Missing(program) => missing_program(server, program),
        ArchiveFailure::Taken => Text::new(
            "Den Namen gibt es inzwischen schon.",
            "The name is taken by now.",
        )
        .into(),
        ArchiveFailure::Program(said) => said.clone(),
        ArchiveFailure::Remote(error) => remote_error(error).to_string(),
        ArchiveFailure::Refused(Refusal::ControlName(_)) => Text::new(
            "Ein Name enthält Steuerzeichen, und die Programme des Servers würden ihn falsch \
             lesen.",
            "A name contains control characters, which the programs of the server would misread.",
        )
        .into(),
        ArchiveFailure::Refused(_) | ArchiveFailure::Changed => Text::new(
            "Der Server ist damit nicht fertig geworden.",
            "The server couldn't cope with it.",
        )
        .into(),
    };
    match language() {
        German => format!("{archive} wurde nicht gepackt. {reason}"),
        English => format!("{archive} was not compressed. {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_names_the_entry_it_is_about() {
        let link = ArchiveFailure::Refused(Refusal::LinkOutside {
            link: "shop/uploads".into(),
            target: "/etc".into(),
        });
        let (reason, entry) = not_unpacked(&link, "web");
        assert!(reason.starts_with("Ein Link zeigt"), "{reason}");
        assert_eq!(entry.as_deref(), Some("shop/uploads zeigt auf /etc"));

        let missing = ArchiveFailure::Missing("unzip".into());
        assert_eq!(
            not_unpacked(&missing, "web"),
            ("Auf web fehlt das Programm unzip.".into(), None)
        );
    }
}

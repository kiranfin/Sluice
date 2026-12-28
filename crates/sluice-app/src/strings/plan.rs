//! What a plan does not copy, in words.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_remote::{Plan, Skip};

/// The entries a plan or a comparison leaves out, with the reason.
#[must_use]
pub fn left_out(entries: &[(String, Skip)]) -> String {
    let listed: Vec<String> = entries
        .iter()
        .take(3)
        .map(|(name, why)| {
            let why = match why {
                Skip::UnsafeName => Text::new("unsicherer Name", "unsafe name"),
                Skip::LinkedFolder => Text::new("Verknüpfung zu einem Ordner", "link to a folder"),
                Skip::Clash => Text::new("Name schon anders belegt", "name already in other use"),
                Skip::Unreadable => Text::new("nicht lesbar", "not readable"),
            };
            format!("{name} ({why})")
        })
        .collect();
    let more = entries.len().saturating_sub(listed.len());
    let rest = match language() {
        _ if more == 0 => String::new(),
        German => format!(" und {more} weitere"),
        English => format!(" and {more} more"),
    };
    let lead = Text::new("Ausgelassen", "Left out");
    format!("{lead}: {}{rest}", listed.join(", "))
}

/// What a plan leaves where it is, if anything.
#[must_use]
pub fn plan_note(plan: &Plan) -> Option<String> {
    let skipped = (!plan.skipped.is_empty()).then(|| left_out(&plan.skipped));
    let unchanged = (plan.unchanged > 0).then(|| unchanged(plan.unchanged));
    let parts: Vec<String> = skipped.into_iter().chain(unchanged).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn unchanged(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 unveränderte Datei nicht erneut gesendet".to_owned(),
        (German, _) => format!("{count} unveränderte Dateien nicht erneut gesendet"),
        (English, 1) => "1 unchanged file not sent again".to_owned(),
        (English, _) => format!("{count} unchanged files not sent again"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stays_is_said_once_for_names_and_unchanged_files() {
        let mut plan = Plan::default();
        assert_eq!(plan_note(&plan), None);
        plan.unchanged = 1;
        let one = "1 unveränderte Datei nicht erneut gesendet";
        assert_eq!(plan_note(&plan).as_deref(), Some(one));

        plan.unchanged = 3;
        plan.skipped = vec![("a".to_owned(), Skip::Clash)];

        let both = "Ausgelassen: a (Name schon anders belegt) · \
                    3 unveränderte Dateien nicht erneut gesendet";
        assert_eq!(plan_note(&plan).as_deref(), Some(both));
    }

    #[test]
    fn a_long_list_of_left_out_names_is_shortened() {
        let entries: Vec<(String, Skip)> = ["a", "b", "c", "d"]
            .map(|name| (name.to_owned(), Skip::Clash))
            .into();
        assert!(left_out(&entries).ends_with("c (Name schon anders belegt) und 1 weitere"));
    }
}

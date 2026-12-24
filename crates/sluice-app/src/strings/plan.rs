//! What a plan does not copy, in words.

use sluice_remote::{Plan, Skip};

/// The entries a plan or a comparison leaves out, with the reason.
#[must_use]
pub fn left_out(entries: &[(String, Skip)]) -> String {
    let listed: Vec<String> = entries
        .iter()
        .take(3)
        .map(|(name, why)| {
            let why = match why {
                Skip::UnsafeName => "unsicherer Name",
                Skip::LinkedFolder => "Verknüpfung zu einem Ordner",
                Skip::Clash => "Name schon anders belegt",
                Skip::Unreadable => "nicht lesbar",
            };
            format!("{name} ({why})")
        })
        .collect();
    let more = entries.len().saturating_sub(listed.len());
    let rest = if more > 0 {
        format!(" und {more} weitere")
    } else {
        String::new()
    };
    format!("Ausgelassen: {}{rest}", listed.join(", "))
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
    if count == 1 {
        "1 unveränderte Datei nicht erneut gesendet".to_owned()
    } else {
        format!("{count} unveränderte Dateien nicht erneut gesendet")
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

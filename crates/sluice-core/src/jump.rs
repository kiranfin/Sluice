//! Typing into a list goes to the first name that starts so, as in the Explorer.

use std::time::{Duration, Instant};

/// After this long without a key, typing starts over.
const PAUSE: Duration = Duration::from_secs(1);

/// What has been typed into a list lately.
#[derive(Debug, Default)]
pub struct TypeAhead {
    typed: String,
    last: Option<Instant>,
}

impl TypeAhead {
    /// Takes in `text`, typed at `now`, and returns the position of the name to go to.
    /// `current` is where the list is. The same letter again goes on to the next name that
    /// starts with it.
    pub fn press<'a>(
        &mut self,
        text: &str,
        now: Instant,
        names: impl IntoIterator<Item = &'a str>,
        current: Option<usize>,
    ) -> Option<usize> {
        if self.last.is_none_or(|last| now - last > PAUSE) {
            self.typed.clear();
        }
        self.last = Some(now);
        self.typed.push_str(&text.to_lowercase());
        let first = self.typed.chars().next()?;
        let repeated = self.typed.chars().all(|character| character == first);
        let start = if repeated {
            &self.typed[..first.len_utf8()]
        } else {
            &self.typed
        };
        let hits: Vec<usize> = names
            .into_iter()
            .enumerate()
            .filter(|(_, name)| name.to_lowercase().starts_with(start))
            .map(|(at, _)| at)
            .collect();
        let here = hits.iter().position(|&at| Some(at) == current);
        let next = match here {
            Some(here) if repeated => (here + 1) % hits.len(),
            _ => 0,
        };
        hits.get(next).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 5] = ["assets", "Backup", "blog", "index.html", "Über.txt"];

    /// Types one key after the other, `after` milliseconds apart, moving as the list would.
    fn typed(keys: &[(&str, u64)]) -> Option<&'static str> {
        let (mut ahead, mut now) = (TypeAhead::default(), Instant::now());
        let mut current = None;
        for &(key, after) in keys {
            now += Duration::from_millis(after);
            current = ahead.press(key, now, NAMES, current).or(current);
        }
        current.map(|at| NAMES[at])
    }

    #[test]
    fn letters_typed_quickly_narrow_down_and_capitals_do_not_matter() {
        assert_eq!(typed(&[("b", 0)]), Some("Backup"));
        assert_eq!(typed(&[("B", 0), ("l", 300)]), Some("blog"));
        assert_eq!(typed(&[("ü", 0)]), Some("Über.txt"));
    }

    #[test]
    fn the_same_letter_again_goes_to_the_next_name_and_round() {
        assert_eq!(typed(&[("b", 0), ("b", 200)]), Some("blog"));
        assert_eq!(typed(&[("b", 0), ("b", 200), ("b", 200)]), Some("Backup"));
        assert_eq!(typed(&[("b", 0), ("b", 2000)]), Some("blog"));
    }

    #[test]
    fn after_a_pause_typing_starts_over() {
        assert_eq!(typed(&[("b", 0), ("i", 1500)]), Some("index.html"));
        assert_eq!(typed(&[("b", 0), ("i", 500)]), Some("Backup"));
    }

    #[test]
    fn what_no_name_starts_with_leads_nowhere() {
        assert_eq!(typed(&[("x", 0)]), None);
    }
}

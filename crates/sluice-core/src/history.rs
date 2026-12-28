//! The way through the folders a list has shown, to go back and forward along it.

/// How many places the way back holds; the oldest is forgotten first.
pub const LONGEST_WAY: usize = 100;

/// Which way along the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// To what was shown before.
    Back,
    /// To what going back has left.
    Forward,
}

/// The places before and after the one on screen, which the history does not hold itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History<T> {
    /// The one that was left last comes last.
    back: Vec<T>,
    /// The one that going back left last comes last.
    forward: Vec<T>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            back: Vec::new(),
            forward: Vec::new(),
        }
    }
}

impl<T> History<T> {
    /// Notes that `left` gave way to a place that was asked for, which ends the way forward.
    pub fn visit(&mut self, left: T) {
        self.forward.clear();
        push(&mut self.back, left);
    }

    /// Notes that going back left `current` although there was no way back to take.
    pub fn retreat(&mut self, current: T) {
        push(&mut self.forward, current);
    }

    /// The place `steps` steps away, or the last one there is, with how far that is.
    #[must_use]
    pub fn ahead(&self, way: Way, steps: usize) -> Option<(usize, &T)> {
        let side = self.side(way);
        let steps = steps.clamp(1, side.len().max(1));
        let entry = side.get(side.len().checked_sub(steps)?)?;
        Some((steps, entry))
    }

    /// Goes `steps` steps away from `current`. What lies in between, and `current`, can be
    /// gone to the other way round.
    pub fn go(&mut self, way: Way, steps: usize, current: T) {
        let (from, to) = match way {
            Way::Back => (&mut self.back, &mut self.forward),
            Way::Forward => (&mut self.forward, &mut self.back),
        };
        let mut left = current;
        for _ in 0..steps {
            let Some(next) = from.pop() else { break };
            push(to, left);
            left = next;
        }
    }

    /// Drops the place `steps` steps away, which is gone. Places that are then next to
    /// `current` and are the same as it lead nowhere and go with it.
    pub fn forget(&mut self, way: Way, steps: usize, same_as_current: impl Fn(&T) -> bool) {
        let side = match way {
            Way::Back => &mut self.back,
            Way::Forward => &mut self.forward,
        };
        if let Some(index) = side.len().checked_sub(steps.max(1)) {
            side.remove(index);
        }
        while side.last().is_some_and(&same_as_current) {
            side.pop();
        }
    }

    fn side(&self, way: Way) -> &[T] {
        match way {
            Way::Back => &self.back,
            Way::Forward => &self.forward,
        }
    }
}

fn push<T>(side: &mut Vec<T>, entry: T) {
    if side.len() == LONGEST_WAY {
        side.remove(0);
    }
    side.push(entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A history that went from `a` over `b` and `c` to `d`, which is on screen.
    fn way() -> History<char> {
        let mut history = History::default();
        for left in ['a', 'b', 'c'] {
            history.visit(left);
        }
        history
    }

    fn next(history: &History<char>, way: Way) -> Option<char> {
        history.ahead(way, 1).map(|(_, entry)| *entry)
    }

    #[test]
    fn going_back_leads_forward_again() {
        let mut history = way();
        assert_eq!(next(&history, Way::Back), Some('c'));
        assert_eq!(next(&history, Way::Forward), None);

        history.go(Way::Back, 1, 'd');
        assert_eq!(next(&history, Way::Back), Some('b'));
        assert_eq!(next(&history, Way::Forward), Some('d'));

        history.go(Way::Forward, 1, 'c');
        assert_eq!(history, way());
    }

    #[test]
    fn several_steps_keep_the_places_in_between() {
        let mut history = way();
        assert_eq!(history.ahead(Way::Back, 2), Some((2, &'b')));
        assert_eq!(history.ahead(Way::Back, 9), Some((3, &'a')), "no further");

        history.go(Way::Back, 3, 'd');

        assert_eq!(next(&history, Way::Back), None);
        assert_eq!(history.ahead(Way::Forward, 1), Some((1, &'b')));
        assert_eq!(history.ahead(Way::Forward, 3), Some((3, &'d')));
    }

    #[test]
    fn going_back_past_the_start_still_leads_forward() {
        let mut history = History::default();

        history.retreat('d');

        assert_eq!(next(&history, Way::Forward), Some('d'));
        assert_eq!(next(&history, Way::Back), None);
    }

    #[test]
    fn a_new_place_ends_the_way_forward() {
        let mut history = way();
        history.go(Way::Back, 1, 'd');

        history.visit('c');

        assert_eq!(next(&history, Way::Forward), None);
        assert_eq!(next(&history, Way::Back), Some('c'));
    }

    #[test]
    fn a_place_that_is_gone_leaves_the_way() {
        let mut history = History::default();
        for left in ['a', 'd', 'b'] {
            history.visit(left);
        }

        history.forget(Way::Back, 1, |entry| *entry == 'd');

        assert_eq!(next(&history, Way::Back), Some('a'), "d is on screen");
    }

    #[test]
    fn only_the_last_hundred_places_are_kept() {
        let mut history = History::default();
        for left in 0..=LONGEST_WAY {
            history.visit(left);
        }

        assert_eq!(history.ahead(Way::Back, 1), Some((1, &LONGEST_WAY)));
        assert_eq!(
            history.ahead(Way::Back, usize::MAX),
            Some((LONGEST_WAY, &1))
        );
    }
}

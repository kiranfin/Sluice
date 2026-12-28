//! How far a turned wheel still has to go, and how much of that the next frame takes.

use std::time::{Duration, Instant};

/// How long one notch takes to arrive.
pub(super) const DURATION: Duration = Duration::from_millis(120);

/// The way is counted in these parts of a line: sums of them are exact, so that a list
/// ends exactly where it would have ended at once.
pub(super) const PARTS: i32 = 64;

/// Parts of a line, across and down.
pub(super) type Way = (i32, i32);

/// The way of the wheel that is under way.
#[derive(Debug)]
pub(super) struct Glide {
    way: Way,
    gone: Way,
    since: Instant,
}

/// What is left of one axis once `more` comes in: turning round drops the rest.
fn joined(way: i32, gone: i32, more: i32) -> i32 {
    let rest = way - gone;
    if i64::from(rest) * i64::from(more) < 0 {
        more
    } else {
        rest.saturating_add(more)
    }
}

/// How much of `way` is behind after `part` of the time: fast at first, then slower.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn eased(way: i32, part: f32) -> i32 {
    let left = 1. - part.clamp(0., 1.);
    (way as f32 * (1. - left * left * left)).round() as i32
}

impl Glide {
    pub(super) fn new(way: Way, now: Instant) -> Self {
        Self {
            way,
            gone: (0, 0),
            since: now,
        }
    }

    /// Another notch while the list still moves.
    pub(super) fn add(&mut self, more: Way, now: Instant) {
        self.way = (
            joined(self.way.0, self.gone.0, more.0),
            joined(self.way.1, self.gone.1, more.1),
        );
        self.gone = (0, 0);
        self.since = now;
    }

    /// What to move by now.
    pub(super) fn advance(&mut self, now: Instant) -> Way {
        let passed = now.saturating_duration_since(self.since);
        let part = passed.as_secs_f32() / DURATION.as_secs_f32();
        let next = (eased(self.way.0, part), eased(self.way.1, part));
        let step = (next.0 - self.gone.0, next.1 - self.gone.1);
        self.gone = next;
        step
    }

    pub(super) fn arrived(&self) -> bool {
        self.gone == self.way
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTCH: Way = (0, -3 * PARTS);

    fn after(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn a_notch_arrives_after_its_time_in_exact_parts() {
        let start = Instant::now();
        let mut glide = Glide::new(NOTCH, start);
        let steps: Vec<i32> = [7, 14, 60, 119, 120]
            .map(|millis| glide.advance(after(start, millis)).1)
            .into();
        assert_eq!(steps.iter().sum::<i32>(), NOTCH.1);
        assert!(glide.arrived());
    }

    #[test]
    fn it_is_fast_at_first_and_slower_at_the_end() {
        let start = Instant::now();
        let mut glide = Glide::new(NOTCH, start);
        let first = glide.advance(after(start, 40)).1.abs();
        let second = glide.advance(after(start, 80)).1.abs();
        let third = glide.advance(after(start, 120)).1.abs();
        assert!(first > second && second > third, "{first} {second} {third}");
    }

    #[test]
    fn another_notch_adds_to_the_way_that_is_left() {
        let start = Instant::now();
        let mut glide = Glide::new(NOTCH, start);
        let gone = glide.advance(after(start, 60)).1;
        glide.add(NOTCH, after(start, 60));
        let rest = glide.advance(after(start, 180)).1;
        assert_eq!(gone + rest, 2 * NOTCH.1);
        assert!(glide.arrived());
    }

    #[test]
    fn turning_round_drops_the_rest_at_once() {
        let start = Instant::now();
        let mut glide = Glide::new(NOTCH, start);
        glide.advance(after(start, 30));
        glide.add((0, 3 * PARTS), after(start, 30));
        assert_eq!(glide.advance(after(start, 200)), (0, 3 * PARTS));
    }
}

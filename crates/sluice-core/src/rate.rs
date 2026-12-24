//! How fast something is going and how long it still takes.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// Older samples do not count, so that the number follows what happens now.
const WINDOW: Duration = Duration::from_secs(5);
/// Before this, a speed says more about chance than about the connection.
const ENOUGH: Duration = Duration::from_secs(1);

/// A total that grows, watched over the last few seconds.
#[derive(Debug, Default)]
pub struct Rate {
    samples: VecDeque<(Instant, u64)>,
}

impl Rate {
    /// Notes how much there was in all at `now`.
    pub fn add(&mut self, now: Instant, total: u64) {
        self.samples.push_back((now, total));
        // One sample at or before the start of the window stays as what it counts from.
        while let Some(&(second, _)) = self.samples.get(1) {
            if now.saturating_duration_since(second) < WINDOW {
                break;
            }
            self.samples.pop_front();
        }
    }

    /// The total noted last.
    #[must_use]
    pub fn latest(&self) -> u64 {
        self.samples.back().map_or(0, |&(_, total)| total)
    }

    /// Growth per second, once there is enough to tell.
    #[must_use]
    pub fn per_second(&self) -> Option<u64> {
        let (span, grown) = self.window()?;
        (span >= ENOUGH).then(|| saturate(u128::from(grown) * 1000 / span.as_millis()))
    }

    /// How long `left` more would take at this speed; `None` while nothing grows.
    #[must_use]
    pub fn time_for(&self, left: u64) -> Option<Duration> {
        let (span, grown) = self.window()?;
        let millis = (span.as_millis() * u128::from(left)).checked_div(u128::from(grown))?;
        Some(Duration::from_millis(saturate(millis)))
    }

    /// The time between the oldest and the newest sample and the growth in it.
    fn window(&self) -> Option<(Duration, u64)> {
        let (&(from, before), &(to, after)) = (self.samples.front()?, self.samples.back()?);
        let span = to.saturating_duration_since(from);
        (!span.is_zero()).then(|| (span, after.saturating_sub(before)))
    }
}

fn saturate(value: u128) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

/// The time left in steps coarse enough not to jitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeLeft {
    /// A few seconds.
    Soon,
    /// Less than a minute.
    HalfMinute,
    /// Rounded minutes.
    Minutes(u64),
    /// Rounded hours, from an hour and a half on.
    Hours(u64),
}

impl TimeLeft {
    /// The step `left` falls into.
    #[must_use]
    pub fn of(left: Duration) -> Self {
        match left.as_secs() {
            0..10 => Self::Soon,
            10..45 => Self::HalfMinute,
            seconds @ 45..5400 => Self::Minutes((seconds.saturating_add(30) / 60).max(1)),
            seconds => Self::Hours(seconds.saturating_add(1800) / 3600),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(samples: &[(u64, u64)]) -> Rate {
        let start = Instant::now();
        let mut rate = Rate::default();
        for &(millis, total) in samples {
            rate.add(start + Duration::from_millis(millis), total);
        }
        rate
    }

    #[test]
    fn says_nothing_before_a_second_has_passed() {
        assert_eq!(rate(&[]).per_second(), None);
        assert_eq!(rate(&[(0, 0), (900, 500)]).per_second(), None);
        assert_eq!(rate(&[(0, 0), (2000, 500)]).per_second(), Some(250));
    }

    #[test]
    fn only_the_last_five_seconds_count() {
        let slowed = rate(&[(0, 0), (1000, 9000), (3000, 9200), (6000, 9500)]);
        assert_eq!(slowed.per_second(), Some(100));
        assert_eq!(slowed.latest(), 9500);
    }

    #[test]
    fn a_stall_longer_than_the_window_is_a_speed_of_zero() {
        let stalled = rate(&[(0, 0), (1000, 800), (4000, 800), (8000, 800), (9000, 800)]);
        assert_eq!(stalled.per_second(), Some(0));
        assert_eq!(stalled.time_for(100), None);
    }

    #[test]
    fn the_rest_takes_as_long_as_the_same_amount_did() {
        let steady = rate(&[(0, 0), (2000, 400)]);
        assert_eq!(steady.time_for(1000), Some(Duration::from_secs(5)));
        assert_eq!(steady.time_for(0), Some(Duration::ZERO));
    }

    #[test]
    fn the_time_left_is_coarse() {
        let of = |seconds| TimeLeft::of(Duration::from_secs(seconds));
        assert_eq!(of(9), TimeLeft::Soon);
        assert_eq!(of(10), TimeLeft::HalfMinute);
        assert_eq!(of(45), TimeLeft::Minutes(1));
        assert_eq!(of(100), TimeLeft::Minutes(2));
        assert_eq!(of(5399), TimeLeft::Minutes(90));
        assert_eq!(of(5400), TimeLeft::Hours(2));
        assert_eq!(of(u64::MAX), TimeLeft::Hours(u64::MAX / 3600));
    }
}

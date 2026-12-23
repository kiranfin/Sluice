//! The rules of the transfer queue.

use std::time::Duration;

/// Transfers that may run at once for one server, so that browsing stays quick.
pub const PARALLEL_TRANSFERS: usize = 3;

/// Attempts after the first one before a transfer is given up.
const RETRIES: u32 = 5;

/// How long to wait before retry number `retry`, counted from one, or `None` to give up.
/// The pauses double: 1, 2, 4, 8 and 16 seconds.
#[must_use]
pub fn retry_delay(retry: u32) -> Option<Duration> {
    (1..=RETRIES)
        .contains(&retry)
        .then(|| Duration::from_secs(1 << (retry - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pauses_grow_and_then_it_is_over() {
        let pauses: Vec<u64> = (1..)
            .map_while(retry_delay)
            .map(|pause| pause.as_secs())
            .collect();
        assert_eq!(pauses, [1, 2, 4, 8, 16]);
        assert_eq!(retry_delay(0), None);
    }
}

//! Sizes and times as the user reads them.

use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

use crate::strings;

/// The end of a path, for places where a long one has no room. The end names the folder.
#[must_use]
pub fn short_path(path: &str, letters: usize) -> String {
    let cut = path.chars().count().checked_sub(letters);
    match cut {
        Some(over) if over > 0 => {
            let rest: String = path.chars().skip(over + 1).collect();
            format!("…{rest}")
        }
        _ => path.to_owned(),
    }
}

/// Bytes with one decimal from a kilobyte on, in the German way: `8,4 KB`.
#[must_use]
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    // Precision is irrelevant for a number shown with one decimal.
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1023.95 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
}

/// A whole number with dots between groups of three, in the German way: `12.000`.
#[must_use]
pub fn grouped(number: u32) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push('.');
        }
        text.push(digit);
    }
    text
}

/// Bytes per second, such as `4,2 MB/s`.
#[must_use]
pub fn speed(bytes: u64) -> String {
    format!("{}/s", size(bytes))
}

fn local(seconds: i64, zone: &TimeZone) -> Option<ZonedDateTime> {
    let instant = Timestamp::from_second(seconds).ok()?;
    Some(instant.to_zoned_datetime(zone.clone()))
}

fn month(names: &[&'static str; 12], time: &ZonedDateTime) -> &'static str {
    usize::try_from(time.month() - 1)
        .ok()
        .and_then(|index| names.get(index).copied())
        .unwrap_or_default()
}

/// The time of day, such as `18:33`.
#[must_use]
pub fn clock(seconds: i64, zone: &TimeZone) -> String {
    local(seconds, zone).map_or_else(String::new, |time| of_day(&time))
}

fn of_day(time: &ZonedDateTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Today and yesterday with the time, otherwise the day; the year only if it differs.
#[must_use]
pub fn date(seconds: i64, now: i64, zone: &TimeZone) -> String {
    let (Some(time), Some(now)) = (local(seconds, zone), local(now, zone)) else {
        return String::new();
    };
    let clock = of_day(&time);
    if time.date() == now.date() {
        return format!("{}, {clock}", strings::TODAY);
    }
    if now.date().yesterday().ok() == Some(time.date()) {
        return format!("{}, {clock}", strings::YESTERDAY);
    }
    let day = format!("{}. {}", time.day(), month(&strings::MONTHS_SHORT, &time));
    if time.year() == now.year() {
        day
    } else {
        format!("{day} {}", time.year())
    }
}

/// A day written out, such as `14. November`; with the year if it is not this one.
#[must_use]
pub fn day(seconds: i64, now: i64, zone: &TimeZone) -> String {
    let (Some(time), Some(now)) = (local(seconds, zone), local(now, zone)) else {
        return String::new();
    };
    let day = format!("{}. {}", time.day(), month(&strings::MONTHS, &time));
    if time.year() == now.year() {
        day
    } else {
        format!("{day} {}", time.year())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-22 19:00:00 UTC.
    const NOW: i64 = 1_797_966_000;
    const DAY: i64 = 86_400;

    #[test]
    fn large_numbers_are_grouped_by_three() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(8_192), "8.192");
        assert_eq!(grouped(12_000_000), "12.000.000");
    }

    #[test]
    fn long_paths_keep_their_end() {
        assert_eq!(short_path("/var/log", 48), "/var/log");
        let long = format!("/{}/uploads", "a".repeat(60));
        let short = short_path(&long, 48);
        assert_eq!(short.chars().count(), 48);
        assert!(
            short.starts_with('…') && short.ends_with("/uploads"),
            "{short}"
        );
    }

    #[test]
    fn sizes_use_one_decimal_and_a_comma() {
        assert_eq!(size(0), "0 B");
        assert_eq!(size(96), "96 B");
        assert_eq!(size(8_602), "8,4 KB");
        assert_eq!(size(1_887_437), "1,8 MB");
        assert_eq!(size(1_048_575), "1,0 MB");
        assert_eq!(size(3 << 30), "3,0 GB");
    }

    #[test]
    fn recent_days_are_named() {
        let utc = TimeZone::UTC;
        assert_eq!(date(NOW - 300, NOW, &utc), "Heute, 18:55");
        assert_eq!(date(NOW - DAY, NOW, &utc), "Gestern, 19:00");
        assert_eq!(date(NOW - 2 * DAY, NOW, &utc), "20. Dez.");
        assert_eq!(date(NOW - 400 * DAY, NOW, &utc), "17. Nov. 2025");
    }

    #[test]
    fn a_day_is_written_out() {
        assert_eq!(day(NOW - 38 * DAY, NOW, &TimeZone::UTC), "14. November");
    }
}

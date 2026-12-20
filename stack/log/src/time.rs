//! The time stamp of a line: RFC 3339 in UTC, from `SystemTime`, with no
//! library.
//!
//! Owns: `rfc3339`.
//! Never absorbs: reading the clock, which the logger does.
//! The text is `2024-02-29T23:59:59.123Z` (RFC 3339 section 5.6, `Z` for UTC,
//! three digits of fraction, cut and not rounded). The calendar is the
//! proleptic Gregorian one, counted from days by Howard Hinnant's
//! `civil_from_days`. A time before 1970 is rounded down, as after 1970. The
//! format has four digits for the year, so a time outside 0000-01-01 to
//! 9999-12-31 is held at the nearest end instead of being written wrongly.

use std::time::{SystemTime, UNIX_EPOCH};

const DAY_MS: i128 = 86_400_000;
/// 0000-01-01 and 9999-12-31, as days from 1970-01-01.
const FIRST_DAY: i128 = -719_528;
const LAST_DAY: i128 = 2_932_896;

pub fn rfc3339(time: SystemTime) -> String {
    let ms: i128 = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_millis() as i128,
        // Before 1970: the distance is rounded up, so the time is rounded down.
        Err(before) => -(before.duration().as_nanos().div_ceil(1_000_000) as i128),
    };
    let ms = ms.clamp(FIRST_DAY * DAY_MS, (LAST_DAY + 1) * DAY_MS - 1);
    let (days, rest) = (ms.div_euclid(DAY_MS) as i64, ms.rem_euclid(DAY_MS) as u32);
    let (year, month, day) = civil(days);
    let (secs, millis) = (rest / 1000, rest % 1000);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

/// Year, month (1 to 12) and day of the month, `days` after 1970-01-01.
pub(crate) fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months counted from March, so that February is the last and the leap day its end.
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u32;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 } as u32;
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

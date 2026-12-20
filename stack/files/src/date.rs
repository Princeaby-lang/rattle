//! HTTP dates (RFC 9110 section 5.6.7), as seconds since 1970-01-01 UTC.
//!
//! Owns: `parse` and `format`. No clock and no time zone library: the
//! calendar is plain integer arithmetic, and "now" is an argument.
//! Never absorbs: reading the clock, which is `serve`.
//! The properties it keeps, tested in `tests.rs`: `parse` takes all three
//! formats (`Sun, 06 Nov 1994 08:49:37 GMT`, `Sunday, 06-Nov-94 08:49:37
//! GMT`, `Sun Nov  6 08:49:37 1994`) and nothing else: the grammar is case
//! sensitive and has no extra blanks, a day must exist in its month (leap
//! years by the Gregorian rule), hours, minutes and seconds must be in
//! range, so a malformed date is `None` and the field that held it is ignored
//! by the caller; the day name is read but not checked against the date, as
//! RFC 5322 lets a recipient do; a leap second (`:60`) is refused; a two-digit
//! year is the one within 50 years of `now`, as the RFC says (a date that
//! would be more than 50 years ahead is the most recent year before it with
//! the same two digits); `format` writes only the preferred format, and
//! `parse(format(t)) == t`.

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const LONG_DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// 9999-12-31 23:59:59, the last second that four digits can write.
const LAST: i64 = 253_402_300_799;

/// `t` seconds since the epoch as `Sun, 06 Nov 1994 08:49:37 GMT`. A time
/// outside the years 1970 to 9999 is moved to the nearest end of that range.
pub fn format(t: i64) -> String {
    let t = t.clamp(0, LAST);
    let (days, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let (y, m, d) = civil(days);
    let weekday = (days + 4).rem_euclid(7) as usize; // 1970-01-01 was a Thursday
    format!(
        "{}, {d:02} {} {y:04} {:02}:{:02}:{:02} GMT",
        DAYS[weekday],
        MONTHS[m as usize - 1],
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

/// The seconds since the epoch that `s` says, in any of the three formats.
/// `now` (seconds since the epoch) settles a two-digit year.
pub fn parse(s: &str, now: i64) -> Option<i64> {
    let parts: Vec<&str> = s.split(' ').collect();
    match parts.as_slice() {
        // IMF-fixdate
        [name, day, month, year, time, "GMT"] if short_day(name.strip_suffix(',')?) => {
            instant(number(year, 4)?, month, number(day, 2)?, time)
        }
        // rfc850-date
        [name, date, time, "GMT"] if LONG_DAYS.contains(&name.strip_suffix(',')?) => {
            let mut fields = date.split('-');
            let (day, month, year) = (fields.next()?, fields.next()?, fields.next()?);
            if fields.next().is_some() {
                return None;
            }
            let (day, year) = (number(day, 2)?, number(year, 2)?);
            let t = instant(whole_century(now) + year, month, day, time)?;
            let t = if t > fifty_years_after(now) { instant(whole_century(now) + year - 100, month, day, time)? } else { t };
            Some(t)
        }
        // asctime-date, whose day is two digits or a blank and one digit
        [name, month, day, time, year] if short_day(name) => instant(number(year, 4)?, month, number(day, 2)?, time),
        [name, month, "", day, time, year] if short_day(name) => instant(number(year, 4)?, month, number(day, 1)?, time),
        _ => None,
    }
}

fn short_day(name: &str) -> bool {
    DAYS.contains(&name)
}

/// `s` if it is exactly `width` ASCII digits.
fn number(s: &str, width: usize) -> Option<i64> {
    if s.len() != width || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// The first year of the century that `now` is in.
fn whole_century(now: i64) -> i64 {
    civil(now.div_euclid(86_400)).0.div_euclid(100) * 100
}

/// `now` plus 50 years, by the calendar.
fn fifty_years_after(now: i64) -> i64 {
    let (y, m, d) = civil(now.div_euclid(86_400));
    let (y, d) = (y + 50, d.min(days_in_month(y + 50, m)));
    days(y, m, d) * 86_400 + now.rem_euclid(86_400)
}

/// The instant of a date and a `hh:mm:ss` time, if both exist.
fn instant(year: i64, month: &str, day: i64, time: &str) -> Option<i64> {
    let month = MONTHS.iter().position(|m| *m == month)? as u32 + 1;
    if day < 1 || day > i64::from(days_in_month(year, month)) {
        return None;
    }
    let bytes = time.as_bytes();
    if bytes.len() != 8 || bytes[2] != b':' || bytes[5] != b':' {
        return None;
    }
    let (h, m, s) = (number(&time[0..2], 2)?, number(&time[3..5], 2)?, number(&time[6..8], 2)?);
    if h > 23 || m > 59 || s > 59 {
        return None;
    }
    Some(days(year, month, day as u32) * 86_400 + h * 3600 + m * 60 + s)
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a calendar date (proleptic Gregorian).
fn days(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let month_from_march = (i64::from(month) + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The calendar date `z` days after 1970-01-01.
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

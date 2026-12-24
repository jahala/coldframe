//! Dates and times, to and from seconds since 1970.

use alloc::format;
use alloc::string::String;

/// The UTC date as `2026-12-25`, by Howard Hinnant's `civil_from_days`: years are counted from
/// 1 March of year 0, so a leap day falls at a year's end, in eras of 400 years.
pub fn date(seconds: u64) -> String {
    let days = seconds / (24 * 60 * 60) + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let shifted = (5 * day + 2) / 153;
    let day = day - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = era * 400 + year + u64::from(month <= 2);
    format!("{year}-{month:02}-{day:02}")
}

/// A time as GitHub writes it, `2026-12-25T09:00:00Z`, in seconds since 1970. The days are
/// Hinnant's `days_from_civil`, the inverse of `date`.
pub fn parse(time: &str) -> Option<u64> {
    let (day, clock) = time.strip_suffix('Z')?.split_once('T')?;
    let [year, month, day_of_month] = numbers(day, '-')?;
    let [hour, minute, second] = numbers(clock, ':')?;
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let year = year.checked_sub(u64::from(month <= 2))?;
    let (era, of_era) = (year / 400, year % 400);
    let of_year = (153 * shifted + 2) / 5 + day_of_month.checked_sub(1)?;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    let midnight = days.checked_sub(719_468)? * 24 * 60 * 60;
    // A day or month that does not exist comes back as another date.
    (hour < 24 && minute < 60 && second < 60 && date(midnight) == day)
        .then_some(midnight + hour * 60 * 60 + minute * 60 + second)
}

/// Three numbers of at most four digits, apart by `mark`.
fn numbers(text: &str, mark: char) -> Option<[u64; 3]> {
    let mut parts = text.split(mark).map(|part| {
        let digits = part.len() <= 4 && part.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| part.parse().ok()).flatten()
    });
    let three = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(three)
}

/// The UTC minute as `2026-12-25 09:00`.
pub fn minute(seconds: u64) -> String {
    let of_day = seconds / 60 % (24 * 60);
    format!("{} {:02}:{:02}", date(seconds), of_day / 60, of_day % 60)
}

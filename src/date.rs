//! Dates, worked out from seconds since 1970.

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

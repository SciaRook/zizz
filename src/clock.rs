//! Parsing and timezone-aware duration calculations for civil clock times and date-times.

use jiff::tz::AmbiguousOffset;
use jiff::{ZonedDateTime, civil};
use std::ops::RangeInclusive;
use std::time::Duration;

/// Parses a 24-hour wall-clock time formatted as `H:MM` or `HH:MM` or `HH:MM:SS`.
///
/// Leading and trailing whitespace is ignored. Returns `None` if the format or any field
/// is out of range. For example, `24:00` or `14:60`.
///
/// # Examples
///
/// ```
/// use jiff::civil;
/// use zizz::parse_clock_time;
///
/// assert_eq!(parse_clock_time("9:05"), Some(civil::time(9, 5, 0, 0)));
/// assert_eq!(parse_clock_time("23:59:59"), Some(civil::time(23, 59, 59, 0)));
/// assert_eq!(parse_clock_time("25:00"), None);
/// ```
pub fn parse_clock_time(input: &str) -> Option<civil::Time> {
    let time_inputs: Vec<&str> = input.trim().split(":").collect();

    match time_inputs[..] {
        [hour, minute] if valid_time_parts(hour, minute, "00") => {
            let hour = hour.parse().ok()?;
            let minute = minute.parse().ok()?;
            civil::Time::new(hour, minute, 0, 0).ok()
        }
        [hour, minute, second] if valid_time_parts(hour, minute, second) => {
            let hour = hour.parse().ok()?;
            let minute = minute.parse().ok()?;
            let second = second.parse().ok()?;
            civil::Time::new(hour, minute, second, 0).ok()
        }
        _ => None,
    }
}

/// Parses a civil date-time formatted as `YYYY-MM-DDTH:MM`, `YYYY-MM-DDTHH:MM`,
/// or `YYYY-MM-DDTHH:MM:SS`.
///
/// Requires an uppercase `T` separator and rejects timezone offsets or trailing `Z`.
/// Leading and trailing whitespace is ignored.
///
/// # Examples
///
/// ```
/// use jiff::civil;
/// use zizz::parse_date_time;
///
/// assert_eq!(
///     parse_date_time("2026-12-24T08:00"),
///     Some(civil::date(2026, 12, 24).at(8, 0, 0, 0))
/// );
/// assert_eq!(parse_date_time("2026-02-29T08:00"), None);
/// ```
pub fn parse_date_time(input: &str) -> Option<civil::DateTime> {
    let (date, time) = input.trim().split_once('T')?;
    let date = parse_date(date)?;
    let time = parse_clock_time(time)?;
    Some(date.to_datetime(time))
}

/// Calculates the duration from `now` until a clock in `now`'s time zone next shows `target`.
///
/// If `target` has already occurred today (or equals `now`'s current clock time), this resolves
/// to the next occurrence tomorrow. Daylight saving time transitions are respected:
///
/// - **Fall-back folds:** picks the first occurrence if it is still in the future, otherwise
///   the second occurrence.
/// - **Spring-forward gaps:** shifts skipped wall-clock times forward by the gap duration.
///   For example, `02:30` becomes `03:30`.
///
/// # Errors
///
/// Returns a [`jiff::Error`] if advancing to tomorrow or resolving the target timestamp
/// overflows `jiff`'s supported date-time range.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use jiff::{ZonedDateTime, civil};
/// use zizz::until_clock_time;
///
/// let now: ZonedDateTime = "2026-12-07T10:00[Europe/Brussels]".parse()?;
/// let wait = until_clock_time(&now, civil::time(14, 30, 0, 0))?;
/// assert_eq!(wait, Duration::from_secs(4 * 3600 + 30 * 60));
/// # Ok::<(), jiff::Error>(())
/// ```
pub fn until_clock_time(now: &ZonedDateTime, target: civil::Time) -> Result<Duration, jiff::Error> {
    let mut next: ZonedDateTime = when_clock_shows(now, now.date(), target)?;

    // Tomorrow's date at `target`, not now plus 24 hours. This is to check against
    // daylight savings time changes where the next day can be 23 or 25 hours long
    if next <= *now {
        next = when_clock_shows(now, now.date().tomorrow()?, target)?;
    }

    Duration::try_from(now.duration_until(&next))
}

/// Calculates the duration from `now` until a clock in `now`'s time zone shows `target`,
/// returning `Ok(None)` if `target` is at or before `now`.
///
/// Ambiguous or skipped wall-clock times during daylight saving time transitions are resolved
/// using the same rules as [`until_clock_time`].
///
/// # Errors
///
/// Returns a [`jiff::Error`] if resolving `target` in `now`'s time zone overflows `jiff`'s
/// supported timestamp range.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use jiff::{ZonedDateTime, civil};
/// use zizz::until_date_time;
///
/// let now: ZonedDateTime = "2026-12-07T10:00[Europe/Brussels]".parse()?;
/// let future = civil::date(2026, 12, 7).at(12, 0, 0, 0);
/// let past = civil::date(2026, 12, 7).at(9, 0, 0, 0);
///
/// assert_eq!(until_date_time(&now, future)?, Some(Duration::from_secs(2 * 3600)));
/// assert_eq!(until_date_time(&now, past)?, None);
/// # Ok::<(), jiff::Error>(())
/// ```
pub fn until_date_time(
    now: &ZonedDateTime,
    target: civil::DateTime,
) -> Result<Option<Duration>, jiff::Error> {
    let target_datetime = when_clock_shows(now, target.date(), target.time())?;

    if target_datetime <= *now {
        return Ok(None);
    }

    Duration::try_from(now.duration_until(&target_datetime)).map(Some)
}

/// When a clock in `now`'s time zone shows `target` on `date`
fn when_clock_shows(
    now: &ZonedDateTime,
    date: civil::Date,
    target: civil::Time,
) -> Result<ZonedDateTime, jiff::Error> {
    // Welcome to DST time loops, where causality goes to die

    let ambig_target = now
        .time_zone()
        .to_ambiguous_zoned_datetime(date.to_datetime(target));

    match ambig_target.offset() {
        AmbiguousOffset::Fold { .. } => {
            // Daylight saving time was invented by someone who hates programmers.

            // The target wall clock time happens twice during a fold.
            // `.earlier()` is the first occurrence before the clock falls back.
            let first = ambig_target.clone().earlier()?;

            // If the first occurrence is still in the future, zizz should wake up then.
            // Otherwise it has already passed, so wait for the second occurrence.
            if first > *now {
                Ok(first)
            } else {
                ambig_target.later()
            }
        }
        // The target wall clock time was skipped when clocks jumped forward.
        // `.compatible()` shifts forward by the gap's duration, e.g. 02:30 -> 03:30
        AmbiguousOffset::Gap { .. } => ambig_target.compatible(),
        AmbiguousOffset::Unambiguous { .. } => ambig_target.unambiguous(),
    }
}

/// Whether `part` is only ASCII digits, with a length in `lengths`
fn is_digits(part: &str, lengths: RangeInclusive<usize>) -> bool {
    lengths.contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
}

/// Parse a date from `input`, written `YYYY-MM-DD`, such as `2026-12-24`
fn parse_date(input: &str) -> Option<civil::Date> {
    let date_parts: Vec<&str> = input.split('-').collect();

    match date_parts[..] {
        [year, month, day]
            if is_digits(year, 4..=4) && is_digits(month, 2..=2) && is_digits(day, 2..=2) =>
        {
            let year = year.parse().ok()?;
            let month = month.parse().ok()?;
            let day = day.parse().ok()?;

            civil::Date::new(year, month, day).ok()
        }
        _ => None,
    }
}

/// Check lengths and chars of time inputs
fn valid_time_parts(hour: &str, minute: &str, second: &str) -> bool {
    is_digits(hour, 1..=2) && is_digits(minute, 2..=2) && is_digits(second, 2..=2)
}

#[cfg(test)]
mod tests;
